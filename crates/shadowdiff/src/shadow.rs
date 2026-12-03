use serde::Serialize;

use crate::diff;
use crate::report::{Mismatch, Report};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SideEffects {
    #[default]
    Allow,
    DryRun,
}

pub struct Shadow<I, O> {
    input: I,
    legacy: Box<dyn FnOnce(I) -> O>,
    new: Box<dyn FnOnce(I) -> O>,
    side_effects: SideEffects,
}

pub fn shadow<I, O>(
    input: I,
    legacy: impl FnOnce(I) -> O + 'static,
    new: impl FnOnce(I) -> O + 'static,
) -> Shadow<I, O> {
    Shadow {
        input,
        legacy: Box::new(legacy),
        new: Box::new(new),
        side_effects: SideEffects::Allow,
    }
}

impl<I, O> Shadow<I, O> {
    pub fn side_effects(mut self, mode: SideEffects) -> Self {
        self.side_effects = mode;
        self
    }

    pub fn run(self) -> Report<O>
    where
        I: Clone,
        O: Serialize,
    {
        let legacy_out = (self.legacy)(self.input.clone());
        let new_out = (self.new)(self.input);
        let mismatches = compare(&legacy_out, &new_out);
        Report::new(
            legacy_out,
            mismatches,
            self.side_effects == SideEffects::DryRun,
        )
    }
}

fn compare<O: Serialize>(legacy: &O, new: &O) -> Vec<Mismatch> {
    match (
        serde_json::to_value(legacy).ok(),
        serde_json::to_value(new).ok(),
    ) {
        (Some(l), Some(n)) => diff::diff_values("", &l, &n)
            .into_iter()
            .map(Mismatch::from_value_diff)
            .collect(),
        _ => vec![Mismatch {
            path: String::new(),
            kind: crate::report::DiffKind::Changed,
            legacy: None,
            new: None,
        }],
    }
}
