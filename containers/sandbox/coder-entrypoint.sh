#!/bin/sh
# coder-entrypoint: per-tool setup before the tool starts. The first argument is the tool
# binary `coder run` launches; claude and pi get setup, anything else goes straight to the
# base entrypoint. Every step must be safe to repeat: the claude data volume persists.

# Set by `coder run`: ANTHROPIC_BASE_URL and ANTHROPIC_API_KEY for claude, OPENAI_API_BASE
# and OPENAI_API_KEY for pi, and optionally PI_CONTEXT_WINDOW (default 16384).

set -eu

readonly PROXY_URL="http://coder-proxy:8080"
readonly WORKSPACE="/workspace"
readonly AGENTS_MD="/etc/coder/AGENTS.md"
readonly BASE_ENTRYPOINT="/usr/local/bin/docker-entrypoint.sh"

log() {
    printf 'coder-entrypoint: %s\n' "$*" >&2
}

die() {
    log "error: $*"
    exit 1
}

# Fail early, with the variable's name, if `coder run` did not provide it.
require_env() {
    [ -n "$(printenv "$1" 2>/dev/null)" ] || die "$1 is not set; this tool must be started with 'coder run'"
}

# Claude Code: skip first-run prompts and keep global preferences with the session data.
configure_claude() {
    data_dir="${HOME}/.claude"
    persistent="${data_dir}/coder-global.json"
    mkdir -p "${data_dir}"

    # Merge into the saved preferences if there are any, else into the image's default.
    CODER_PERSISTENT="${persistent}" CODER_DEFAULT="${HOME}/.claude.json" CODER_WORKSPACE="${WORKSPACE}" node <<'JS'
const fs = require('node:fs');
const {CODER_PERSISTENT: persistent, CODER_DEFAULT: fallback, CODER_WORKSPACE: workspace} = process.env;

function load(file) {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8'));
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    // A corrupt file must not stop the run. Keep it for inspection and start clean.
    console.error(`coder-entrypoint: ${file} is not valid JSON (${error.message}); starting fresh`);
    fs.renameSync(file, `${file}.corrupt`);
    return null;
  }
}

const config = load(persistent) ?? load(fallback) ?? {};
config.hasCompletedOnboarding = true;
config.projects ??= {};
config.projects[workspace] ??= {};
config.projects[workspace].hasTrustDialogAccepted = true;
fs.writeFileSync(persistent, JSON.stringify(config, null, 2) + '\n', {mode: 0o600});
JS

    # Claude Code reads ~/.claude.json; point it at the persistent copy on every start.
    ln -sfn "${persistent}" "${HOME}/.claude.json"

    # Coder's short-lived proxy credential is also accepted as a bearer token. Unlike
    # ANTHROPIC_API_KEY, that does not trigger the per-key interactive approval prompt.
    if [ "${ANTHROPIC_BASE_URL:-}" = "${PROXY_URL}" ] && [ -n "${ANTHROPIC_API_KEY:-}" ]; then
        ANTHROPIC_AUTH_TOKEN="${ANTHROPIC_AUTH_TOKEN:-${ANTHROPIC_API_KEY}}"
        export ANTHROPIC_AUTH_TOKEN
        unset ANTHROPIC_API_KEY
    fi
}

# Pi: register coder's proxy as its only provider, with one placeholder model. The proxy
# rewrites the placeholder `default` to the model the run was started with, as it does
# for opencode, so Pi never needs to know the real model name.
configure_pi() {
    require_env OPENAI_API_BASE
    require_env OPENAI_API_KEY

    agent_dir="${HOME}/.pi/agent"
    mkdir -p "${agent_dir}"

    CODER_MODELS_JSON="${agent_dir}/models.json" \
        CODER_PI_MODELS="${CODER_PI_MODELS:-/etc/coder/pi-models.json}" node <<'JS'
const fs = require('node:fs');
const {OPENAI_API_BASE: baseUrl, OPENAI_API_KEY: apiKey, PI_CONTEXT_WINDOW, CODER_MODELS_JSON: file, CODER_PI_MODELS: listFile} = process.env;

const contextWindow = Number(PI_CONTEXT_WINDOW || 16384);
if (!Number.isInteger(contextWindow) || contextWindow <= 0) {
  console.error(`coder-entrypoint: error: PI_CONTEXT_WINDOW must be a positive integer, got "${PI_CONTEXT_WINDOW}"`);
  process.exit(1);
}

// The models `coder models refresh` found, baked in by `coder build`; none until then.
let refreshed = [];
try {
  refreshed = JSON.parse(fs.readFileSync(listFile, 'utf8'))
    .filter((m) => m.id !== 'default')
    .map((m) => ({id: m.id, name: m.name || m.id, contextWindow, maxTokens: 4096}));
} catch (e) {
  if (e.code !== 'ENOENT') {
    console.error(`coder-entrypoint: error: cannot read ${listFile}: ${e.message}`);
    process.exit(1);
  }
}

const config = {
  providers: {
    coder: {
      baseUrl,
      api: 'openai-completions',
      apiKey,
      models: [{id: 'default', name: 'coder session model', contextWindow, maxTokens: 4096}, ...refreshed],
    },
  },
};
fs.writeFileSync(file, JSON.stringify(config, null, 2) + '\n', {mode: 0o600});
JS

    # Give Pi the same sandbox facts the other tools get.
    ln -sf "${AGENTS_MD}" "${agent_dir}/AGENTS.md"
}

case "${1:-}" in
    claude) configure_claude ;;
    pi) configure_pi ;;
esac

exec "${BASE_ENTRYPOINT}" "$@"
