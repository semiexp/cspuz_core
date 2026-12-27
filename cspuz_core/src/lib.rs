pub mod arithmetic;
pub mod config;
pub mod csp;
pub mod custom_constraints;
pub mod domain;

pub mod backend;
pub mod encoder;
pub mod integration;
pub mod norm_csp;
pub mod normalizer;
pub mod propagators;

#[cfg(feature = "parser")]
pub mod csugar_cli;

#[cfg(feature = "parser")]
pub mod parser;

pub mod sat;
mod util;

#[cfg(test)]
mod test_utils;

/// The result of solving under a slice of assumptions.
pub enum SolverOutcome<M> {
    Sat(M),
    /// The assumptions at these zero-based input indices suffice to make the
    /// problem unsatisfiable. The core may be empty and need not be minimal.
    Unsat {
        assumption_indices: Vec<usize>,
    },
}

/// The result of solving with a restricted set of decision variables.
pub enum DecisionSolveOutcome<M> {
    /// All SAT variables have been assigned.
    Sat(M),
    /// The solver proved the problem unsatisfiable.
    Unsat,
    /// No more decisions are allowed, but some SAT variables remain unassigned.
    /// The problem may be satisfiable or unsatisfiable.
    Incomplete,
}

impl<M> DecisionSolveOutcome<M> {
    /// Converts a complete model while preserving the other outcomes.
    pub fn map<N>(self, f: impl FnOnce(M) -> N) -> DecisionSolveOutcome<N> {
        match self {
            Self::Sat(model) => DecisionSolveOutcome::Sat(f(model)),
            Self::Unsat => DecisionSolveOutcome::Unsat,
            Self::Incomplete => DecisionSolveOutcome::Incomplete,
        }
    }
}
