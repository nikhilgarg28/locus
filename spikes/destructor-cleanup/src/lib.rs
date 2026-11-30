//! Executable representation probe, NOT a Locus compiler or resource verifier.
//! The private unsafe bridge is justified by Rust ownership in this experiment.
pub mod arena;
mod memory;
pub mod tokens;
pub use memory::{AllocError, Buffer, Owned};
#[cfg(test)]
mod tests;
