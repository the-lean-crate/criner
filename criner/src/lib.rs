#![allow(clippy::unneeded_field_pattern)]
#![deny(unsafe_code)]

pub mod crates_io;
pub mod error;
pub use error::{Error, Result};

pub(crate) mod model;
pub(crate) mod persistence;
pub(crate) mod utils;

mod spawn;
pub(crate) use spawn::spawn;

mod engine;

pub use engine::run;

pub use prodash;
