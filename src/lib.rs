#![doc = include_str!("../README_EN.md")]

#[cfg(feature = "cli")]
pub mod cli;
pub mod error;
pub mod resolver;
pub mod sources;
pub mod url;
