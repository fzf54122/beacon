//! Application use cases. The current single-process composition delegates the
//! pure domain pipeline here while adapters remain replaceable at the boundary.
pub use crate::domain::{assess, check, mark, record_observation, RunSummary};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CheckOptions {
    pub source_id: Option<String>,
}

pub fn run_check(store: &mut crate::domain::Store, options: CheckOptions) -> RunSummary {
    check(store, options.source_id.as_deref())
}
