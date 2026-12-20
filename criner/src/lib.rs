#![allow(clippy::unneeded_field_pattern)]
#![deny(unsafe_code)]

pub mod crates_io;
pub mod error;
pub use error::{Error, Result};

pub(crate) mod model;
pub(crate) mod persistence;
pub(crate) mod utils;
pub mod waste_db;

mod engine;
