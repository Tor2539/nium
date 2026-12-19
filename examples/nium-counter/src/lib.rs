#![forbid(unsafe_code)]
//! Native application generated from `counter.nium`.

include!(concat!(env!("OUT_DIR"), "/counter_generated.rs"));

pub use counter::{CounterState, app, counter_view};
