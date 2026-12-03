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
    tolerate: Option<Box<dyn Fn(&str) -> bool>>,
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
        tolerate: None,
    }
}

impl<I, O> Shadow<I, O> {
    pub fn side_effects(mut self, mode: SideEffects) -> Self {
        self.side_effects = mode;
        self
    }

    pub fn tolerate(mut self, pred: impl Fn(&str) -> bool + 'static) -> Self {
        self.tolerate = Some(Box::new(pred));
        self
    }

    pub fn run(self) -> Report<O>
    where
        I: Clone,
        O: Serialize,
    {
        let legacy_out = (self.legacy)(self.input.clone());
        let new_out = (self.new)(self.input);
        let all = compare(&legacy_out, &new_out);
        let (mismatches, tolerated_vec) = match &self.tolerate {
            Some(pred) => all.into_iter().partition(|m| !pred(&m.path)),
            None => (all, Vec::new()),
        };
        let tolerated = tolerated_vec.len();
        Report::new(
            legacy_out,
            mismatches,
            tolerated,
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
