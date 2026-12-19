#![forbid(unsafe_code)]
//! Nium's public native GPU runtime API.
//!
//! The facade preserves the retained runtime's capabilities while Nium-specific
//! language, theme and component crates are built on explicit public boundaries.

#[doc(inline)]
pub use rune::*;
