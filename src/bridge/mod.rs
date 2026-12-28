//! Pure audio/URL/table/GIF logic used by the Android bridge classes.
//!
//! Android still owns object-field extraction and I/O, but the deterministic
//! algorithms live here so they are covered by host tests.

pub mod gif;
pub mod notice_rules;
pub mod palette_table;
pub mod share_links;
