pub mod audio;
pub mod body;
pub mod bots;
pub mod brain;
pub mod character;
pub mod checkup;
pub mod config;
pub mod dials;
pub mod face;
pub mod fetch;
pub mod friends;
pub mod gadgets;
pub mod house;
pub mod mcp;
pub mod neck;
pub mod phone;
pub mod robot;
pub mod sight;
pub mod skills;
pub mod speech;
pub mod state;
pub mod store;
pub mod timers;
pub mod visitors;
pub mod weather;
pub mod web;

use std::sync::{Mutex, MutexGuard, PoisonError};

pub fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Debug)]
pub struct Plain(String);

impl Plain {
    pub fn error(words: impl Into<String>) -> anyhow::Error {
        Self(words.into()).into()
    }
}

impl std::fmt::Display for Plain {
    fn fmt(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
        out.write_str(&self.0)
    }
}

impl std::error::Error for Plain {}
