use serde_json::Value;
use std::fmt;

use crate::diff::ValueDiff;
use crate::normalize::canonical;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DiffKind {
    Changed,
    Added,
    Removed,
}

impl fmt::Display for DiffKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            DiffKind::Changed => "changed",
            DiffKind::Added => "added",
            DiffKind::Removed => "removed",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone)]
pub struct Mismatch {
    pub path: String,
    pub kind: DiffKind,
    pub legacy: Option<Value>,
    pub new: Option<Value>,
}

impl Mismatch {
    pub(crate) fn from_value_diff(d: ValueDiff) -> Self {
        let kind = match (&d.legacy, &d.new) {
            (Some(_), None) => DiffKind::Removed,
            (None, Some(_)) => DiffKind::Added,
            _ => DiffKind::Changed,
        };
        Mismatch {
            path: d.path,
            kind,
            legacy: d.legacy,
            new: d.new,
        }
    }

    pub fn fingerprint(&self) -> Fingerprint {
        Fingerprint {
            path: self.path.clone(),
            kind: self.kind,
            legacy_size: self.legacy.as_ref().map(|v| canonical(v).len()).unwrap_or(0),
            new_size: self.new.as_ref().map(|v| canonical(v).len()).unwrap_or(0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Fingerprint {
    pub path: String,
    pub kind: DiffKind,
    pub legacy_size: usize,
    pub new_size: usize,
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "path: {} | kind: {} | legacy: {}B | new: {}B",
            if self.path.is_empty() {
                "<root>".to_string()
            } else {
                self.path.trim_start_matches('.').to_string()
            },
            self.kind,
            self.legacy_size,
            self.new_size
        )
    }
}

pub struct Report<O> {
    output: O,
    mismatches: Vec<Mismatch>,
    dry_run: bool,
}

impl<O> Report<O> {
    pub(crate) fn new(output: O, mismatches: Vec<Mismatch>, dry_run: bool) -> Self {
        Report {
            output,
            mismatches,
            dry_run,
        }
    }

    pub fn output(&self) -> &O {
        &self.output
    }

    pub fn into_output(self) -> O {
        self.output
    }

    pub fn has_mismatches(&self) -> bool {
        !self.mismatches.is_empty()
    }

    pub fn mismatches(&self) -> &[Mismatch] {
        &self.mismatches
    }

    pub fn fingerprints(&self) -> Vec<Fingerprint> {
        let mut fps: Vec<Fingerprint> = self.mismatches.iter().map(|m| m.fingerprint()).collect();
        fps.sort();
        fps.dedup();
        fps
    }

    pub fn dry_run_warning(&self) -> Option<String> {
        if self.dry_run {
            Some(
                "warning: DryRun mode is set, but side-effect interception is not implemented yet in v0.1; the new implementation ran for real".to_string(),
            )
        } else {
            None
        }
    }
}
