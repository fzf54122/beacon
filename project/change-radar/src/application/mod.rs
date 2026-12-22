//! Application use cases. The current single-process composition delegates the
//! pure domain pipeline here while adapters remain replaceable at the boundary.
pub use crate::domain::{check, mark, RunResult};
