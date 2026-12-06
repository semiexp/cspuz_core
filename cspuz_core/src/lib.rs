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
