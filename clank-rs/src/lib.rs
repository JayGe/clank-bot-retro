pub mod bots;
pub mod brain;
pub mod camera;
pub mod checkup;
pub mod config;
pub mod ears;
pub mod face;
pub mod follow;
pub mod link;
pub mod memory;
pub mod motors;
pub mod neck;
pub mod rivals;
pub mod robot;
pub mod sound;
pub mod speech;
pub mod state;
pub mod store;
pub mod voice;
pub mod window;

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
