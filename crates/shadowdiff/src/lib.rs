mod diff;
mod normalize;
mod report;
mod shadow;

pub use report::{DiffKind, Fingerprint, Mismatch, Report};
pub use shadow::{shadow, Shadow, SideEffects};
