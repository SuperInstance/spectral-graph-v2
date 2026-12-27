// Dense matrix code reads best with indices.
#![allow(clippy::needless_range_loop)]

pub mod adaptive;
pub mod core;
pub mod fibonacci;
pub mod negative_space;
pub mod perturbation;
pub mod spectral;

pub use adaptive::{AdaptiveThreshold, Signal};
pub use core::{eigen, eigenvalues, Graph, GraphError, MAX_NODES, MAX_WEIGHT};
pub use fibonacci::*;
pub use negative_space::{Failure, NegativeSpace};
pub use perturbation::*;
pub use spectral::*;

/// Compiles and runs the examples in the README.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
