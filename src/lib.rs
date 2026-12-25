// Every HashMap here is built with the default hasher; nothing in this crate ever
// swaps it, so generalizing every signature over BuildHasher is pure boilerplate.
#![allow(clippy::implicit_hasher)]

pub mod agent_hook;
pub mod cli;
pub mod config;
pub mod exit;
pub mod orchestrate;
pub mod paths;
pub mod proxy;
pub mod run_options;
pub mod secrets;
pub mod source_fetch;
