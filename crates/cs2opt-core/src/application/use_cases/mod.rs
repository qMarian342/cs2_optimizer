//! Use cases. Each is a small struct borrowing what it needs, so they can be
//! tested in isolation with fake ports.

mod apply_custom;
mod apply_profile;
mod engine;
mod restore_all;
mod scan_system;

pub use apply_custom::ApplyCustom;
pub use apply_profile::ApplyProfile;
pub use engine::{apply_module, revert_module};
pub use restore_all::RestoreAll;
pub use scan_system::ScanSystem;
