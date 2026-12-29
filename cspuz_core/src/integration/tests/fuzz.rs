use super::IntegrationTester;
use crate::arithmetic::CmpOp;
use crate::csp::test_utils::{csp_all_assignments, is_stmt_satisfied};
use crate::csp::Stmt;
use crate::integration::*;
use crate::sat::{Backend, GraphDivisionMode};
use std::collections::VecDeque;
use std::env;
use std::ops::Range;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum FuzzerLogEncodingMode {
    Never,
    Allow,
    Force,
}

#[derive(Debug, Clone, Copy)]
enum FuzzerGraphDivisionMode {
    None,
    CppImpl,
    RustImpl,
}

#[derive(Debug, Clone, Copy)]
enum FuzzerCheckMode {
    AllAssignments,
    EncodeOnly,
    Assumptions,
}

struct Rng {
    state: u64,
}

const NON_ZERO_FALLBACK_SEED: u64 = 0x9e3779b97f4a7c15;
const XORSHIFT_SHIFT_A: u32 = 13;
const XORSHIFT_SHIFT_B: u32 = 7;
const XORSHIFT_SHIFT_C: u32 = 17;

impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                NON_ZERO_FALLBACK_SEED
            } else {
                seed
            },
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state ^= self.state << XORSHIFT_SHIFT_A;
        self.state ^= self.state >> XORSHIFT_SHIFT_B;
        self.state ^= self.state << XORSHIFT_SHIFT_C;
        self.state
    }

    fn below(&mut self, max: usize) -> usize {
        assert!(0 < max);
        (((self.next_u64() as u128) * (max as u128)) >> 64) as usize
    }

    fn usize(&mut self, range: Range<usize>) -> usize {
        range.start + self.below(range.len())
    }

    fn i32(&mut self, range: Range<i32>) -> i32 {
        (i64::from(range.start) + self.below(range.len()) as i64) as i32
    }

    fn bool(&mut self) -> bool {
        self.below(2) == 0
    }

    fn percent(&mut self, probability: usize) -> bool {
        self.below(100) < probability
    }

    fn choose<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

#[derive(Debug, Clone, Copy)]
struct FuzzTrialConfig {
    mode: FuzzerLogEncodingMode,
    long_mode: bool,
    graph_division_mode: FuzzerGraphDivisionMode,
    check_mode: FuzzerCheckMode,
    domain_product_threshold: Option<usize>,
}

struct ProblemSize {
    num_bool_vars: usize,
    num_int_vars: usize,
    num_exprs: usize,
    max_complexity: usize,
}

impl FuzzTrialConfig {
    fn generate_problem_size(&self, rng: &mut Rng) -> ProblemSize {
        let (num_bool_vars, num_int_vars, num_exprs, max_complexity) =
            match (self.mode, self.graph_division_mode, self.long_mode) {
                (_, FuzzerGraphDivisionMode::CppImpl, _)
                | (_, FuzzerGraphDivisionMode::RustImpl, _) => {
                    (10, rng.usize(1..3), rng.usize(2..5), 5)
                }
                (FuzzerLogEncodingMode::Force, _, false) => {
                    (rng.usize(3..6), rng.usize(1..4), rng.usize(2..8), 7)
                }
                (FuzzerLogEncodingMode::Force, _, true) => {
                    (rng.usize(3..6), rng.usize(1..4), rng.usize(2..12), 7)
                }
                (_, _, false) => (rng.usize(3..6), rng.usize(1..4), rng.usize(2..11), 7),
                (_, _, true) => (rng.usize(3..7), rng.usize(1..5), rng.usize(2..12), 10),
            };

        // Draw again for sparse or unconstrained problems, preserving the original seed sequence.
        let num_exprs = if matches!(self.check_mode, FuzzerCheckMode::Assumptions) {
            rng.below(6)
        } else {
            num_exprs
        };
        ProblemSize {
            num_bool_vars,
            num_int_vars,
            num_exprs,
            max_complexity,
        }
    }

    fn generate_solver_config(&self, rng: &mut Rng) -> Config {
        let mut config = Config {
            use_log_encoding: !matches!(self.mode, FuzzerLogEncodingMode::Never),
            force_use_log_encoding: matches!(self.mode, FuzzerLogEncodingMode::Force),
            graph_division_mode: match self.graph_division_mode {
                FuzzerGraphDivisionMode::RustImpl => GraphDivisionMode::Rust,
                _ => GraphDivisionMode::Cpp,
            },
            ..Config::default()
        };
        if let Some(threshold) = self.domain_product_threshold {
            config.domain_product_threshold = threshold;
        }
        if matches!(self.check_mode, FuzzerCheckMode::Assumptions) {
            config.backend = Backend::Glucose;
            config.use_constant_folding = rng.bool();
            config.merge_equivalent_variables = rng.bool();
        }
        config
    }
}

fn run_single_fuzz_trial(seed: u64, config: FuzzTrialConfig) {
    let result = catch_unwind(|| {
        let mut rng = Rng::new(seed);
        let size = config.generate_problem_size(&mut rng);
        let solver_config = config.generate_solver_config(&mut rng);
        let mut tester = IntegrationTester::with_config(solver_config);

        let graph_division = !matches!(config.graph_division_mode, FuzzerGraphDivisionMode::None);
        let bool_vars: Vec<_> = (0..size.num_bool_vars)
            .map(|_| tester.new_bool_var())
            .collect();
        let domain_range = if graph_division { 0..5 } else { -3..4 };
        let (int_vars, int_var_descs) =
            generate_int_vars(&mut tester, &mut rng, size.num_int_vars, domain_range);
        let mut generator = ProblemGenerator {
            rng: &mut rng,
            bool_vars: &bool_vars,
            int_vars: &int_vars,
            max_complexity: size.max_complexity,
        };
        let mut stmt_descs =
            add_initial_constraints(&mut tester, &mut generator, size.num_exprs, graph_division);

        let check_result = catch_unwind(AssertUnwindSafe(|| match config.check_mode {
            FuzzerCheckMode::EncodeOnly => {
                let _ = tester.solver.encode();
                true
            }
            FuzzerCheckMode::AllAssignments => tester.check_internal(true),
            FuzzerCheckMode::Assumptions => {
                check_with_assumptions(&mut tester, &mut generator, &mut stmt_descs)
            }
        }));
        if !matches!(check_result, Ok(true)) {
            print_failed_problem(&solver_config, &size, &int_var_descs, &stmt_descs);
            match check_result {
                Err(payload) => resume_unwind(payload),
                _ => panic!(),
            }
        }
    });
    if let Err(payload) = result {
        eprintln!("Fuzzer seed: {seed}, config: {config:?}");
        resume_unwind(payload);
    }
}

fn print_failed_problem(
    solver_config: &Config,
    size: &ProblemSize,
    int_var_descs: &[String],
    stmt_descs: &[String],
) {
    eprintln!("Fuzzer failed!");
    eprintln!("Constant folding: {}", solver_config.use_constant_folding);
    eprintln!(
        "Merge equivalent variables: {}",
        solver_config.merge_equivalent_variables
    );
    eprintln!("Num bool vars: {}", size.num_bool_vars);
    eprintln!("Int vars:");
    for desc in int_var_descs {
        eprintln!("- {}", desc);
    }
    eprintln!("Statements:");
    for desc in stmt_descs {
        eprintln!("- {}", desc);
    }
}

fn generate_int_vars(
    tester: &mut IntegrationTester<'_>,
    rng: &mut Rng,
    num_int_vars: usize,
    domain_range: Range<i32>,
) -> (Vec<IntVar>, Vec<String>) {
    let mut int_vars = vec![];
    let mut int_var_descs = vec![];
    for _ in 0..num_int_vars {
        if rng.bool() {
            let a = rng.i32(domain_range.clone());
            let b = rng.i32(domain_range.clone());
            int_vars.push(tester.new_int_var(Domain::range(a.min(b), a.max(b))));
            int_var_descs.push(format!("{}..{}", a.min(b), a.max(b)));
        } else {
            let mut domain = vec![];
            for n in domain_range.clone() {
                if rng.bool() {
                    domain.push(n);
                }
            }
            if domain.is_empty() {
                domain.push(rng.i32(domain_range.clone()));
            }
            int_var_descs.push(format!("{:?}", domain));
            int_vars.push(tester.new_int_var_from_list(domain));
        }
    }

    (int_vars, int_var_descs)
}

fn add_initial_constraints(
    tester: &mut IntegrationTester<'_>,
    generator: &mut ProblemGenerator<'_>,
    num_exprs: usize,
    graph_division: bool,
) -> Vec<String> {
    let mut stmt_descs = vec![];
    let mut add = |stmt: Stmt| {
        let mut buf = vec![];
        let _ = stmt.pretty_print(&mut buf);
        stmt_descs.push(String::from_utf8(buf).unwrap_or_default());
        tester.add_constraint(stmt);
    };
    if graph_division {
        // Keep this draw even though it always returns 1, to preserve existing seeds.
        let n_division_stmts = generator.rng.usize(1..2);
        for _ in 0..n_division_stmts {
            let simple_only = false;
            add(generator.random_graph_division_stmt(simple_only));
        }
    }

    for _ in 0..num_exprs {
        add(generator.random_stmt());
    }
    stmt_descs
}

fn check_with_assumptions(
    tester: &mut IntegrationTester<'_>,
    generator: &mut ProblemGenerator<'_>,
    stmt_descs: &mut Vec<String>,
) -> bool {
    // Compute the oracle before encoding consumes/optimizes the CSP.
    let mut checker = AssumptionChecker {
        bool_vars: generator.bool_vars,
        int_vars: generator.int_vars,
        expected: csp_all_assignments(&tester.solver.csp),
    };
    if !checker.check_round(&mut tester.solver, generator.rng, 0) {
        return false;
    }

    let stmt = generator.random_stmt();
    checker.expected.retain(|a| is_stmt_satisfied(a, &stmt));
    let mut buf = vec![];
    stmt.pretty_print(&mut buf).unwrap();
    stmt_descs.push(format!("[incremental] {}", String::from_utf8(buf).unwrap()));
    tester.add_constraint(stmt);

    checker.check_round(&mut tester.solver, generator.rng, 1)
}

type Assumption = (BoolVar, bool);

struct AssumptionChecker<'a> {
    bool_vars: &'a [BoolVar],
    int_vars: &'a [IntVar],
    expected: Vec<Assignment>,
}

impl AssumptionChecker<'_> {
    fn check_round(&self, solver: &mut IntegratedSolver<'_>, rng: &mut Rng, round: usize) -> bool {
        for assumptions in self.generate_queries(rng) {
            if !self.check_query(solver, &assumptions) {
                eprintln!("Round: {round}, assumptions: {assumptions:?}");
                return false;
            }
        }

        let expected_sat = !self.expected.is_empty();
        if solver.solve().is_some() != expected_sat {
            eprintln!("Unconditional solve disagrees with the oracle after round {round}");
            return false;
        }
        true
    }

    fn generate_queries(&self, rng: &mut Rng) -> Vec<Vec<Assumption>> {
        let mut queries = vec![];
        // Start with a nonempty query, including on a fresh solver. Exercise
        // both polarities, duplicate literals, and contradictory assumptions.
        for &var in self.bool_vars {
            let value = rng.bool();
            queries.push(vec![(var, value)]);
            queries.push(vec![(var, !value)]);
            queries.push(vec![(var, value), (var, value)]);
            queries.push(vec![(var, value), (var, !value)]);
            queries.push(vec![]);
        }

        for _ in 0..8 {
            let len = rng.below(2 * self.bool_vars.len() + 1);
            let assumptions = (0..len)
                .map(|_| (*rng.choose(self.bool_vars), rng.bool()))
                .collect();
            queries.push(assumptions);
        }

        if !self.expected.is_empty() {
            // Guarantee a satisfiable query whenever the base CSP is SAT.
            let assignment = rng.choose(&self.expected);
            queries.push(
                self.bool_vars
                    .iter()
                    .map(|&v| (v, assignment.get_bool(v).unwrap()))
                    .collect(),
            );
        }

        // Previous assumptions, including UNSAT ones, must not persist.
        queries.push(vec![]);
        queries
    }

    fn check_query(&self, solver: &mut IntegratedSolver<'_>, assumptions: &[Assumption]) -> bool {
        match solver.solve_with_assumptions(assumptions) {
            SolverOutcome::Sat(model) => self.check_sat_model(&model, assumptions),
            SolverOutcome::Unsat { assumption_indices } => {
                self.check_unsat_core(assumptions, &assumption_indices)
            }
        }
    }

    fn check_sat_model(&self, model: &Model<'_>, assumptions: &[Assumption]) -> bool {
        let mut actual = Assignment::new();
        for &var in self.bool_vars {
            actual.set_bool(var, model.get_bool(var));
        }
        for &var in self.int_vars {
            actual.set_int(var, model.get_int(var));
        }
        let passed = satisfies_assumptions(&actual, assumptions) && self.expected.contains(&actual);
        if !passed {
            eprintln!("Unexpected SAT model: {actual:?}");
        }
        passed
    }

    fn check_unsat_core(&self, assumptions: &[Assumption], assumption_indices: &[usize]) -> bool {
        // A core need not be minimal or have any particular order.
        let core: Option<Vec<_>> = assumption_indices
            .iter()
            .map(|&i| assumptions.get(i).copied())
            .collect();
        let expected_sat = self.is_sat(assumptions);
        let passed = !expected_sat && core.is_some_and(|core| !self.is_sat(&core));
        if !passed {
            eprintln!(
                "Invalid UNSAT result: indices={assumption_indices:?}, expected_sat={expected_sat}"
            );
        }
        passed
    }

    fn is_sat(&self, assumptions: &[Assumption]) -> bool {
        self.expected
            .iter()
            .any(|a| satisfies_assumptions(a, assumptions))
    }
}

fn satisfies_assumptions(assignment: &Assignment, assumptions: &[Assumption]) -> bool {
    assumptions
        .iter()
        .all(|&(v, b)| assignment.get_bool(v) == Some(b))
}

struct ProblemGenerator<'a> {
    rng: &'a mut Rng,
    bool_vars: &'a [BoolVar],
    int_vars: &'a [IntVar],
    max_complexity: usize,
}

impl ProblemGenerator<'_> {
    fn random_stmt(&mut self) -> Stmt {
        // Weights: 0,1 = AllDifferent, 2 = ActiveVerticesConnected,
        // 3 (feature-gated) = ExtensionSupports, rest = BoolExpr
        #[cfg(feature = "csp-extra-constraints")]
        let mode = self.rng.below(11);
        #[cfg(not(feature = "csp-extra-constraints"))]
        let mode = self.rng.below(10);

        match mode {
            0 | 1 => self.random_alldifferent_stmt(),
            2 => self.random_active_vertices_connected_stmt(),
            #[cfg(feature = "csp-extra-constraints")]
            3 => self.random_extension_supports_stmt(),
            _ => self.random_expr_stmt(),
        }
    }

    fn random_expr_stmt(&mut self) -> Stmt {
        let complexity = self.rng.below(self.max_complexity);
        Stmt::Expr(self.random_bool_expr(complexity))
    }

    fn random_alldifferent_stmt(&mut self) -> Stmt {
        if self.int_vars.is_empty() {
            return self.random_expr_stmt();
        }
        let n = self.rng.usize(2..6);
        let exprs: Vec<IntExpr> = (0..n)
            .map(|_| {
                let c = self.rng.below(self.max_complexity / 2 + 1);
                self.random_int_expr(c)
            })
            .collect();
        Stmt::AllDifferent(exprs)
    }

    fn random_active_vertices_connected_stmt(&mut self) -> Stmt {
        if self.bool_vars.is_empty() {
            return self.random_expr_stmt();
        }
        // 2 to 12 vertices (allowing duplicates)
        let n = self.rng.usize(2..13);
        let simple_expr_ratio = self.rng.usize(15..85);

        let vertex_exprs: Vec<BoolExpr> = (0..n)
            .map(|_| {
                if self.rng.percent(simple_expr_ratio) {
                    self.random_bool_literal_as_expr()
                } else {
                    let c = self.rng.below(self.max_complexity / 2 + 1);
                    self.random_bool_expr(c)
                }
            })
            .collect();
        let mut edges = vec![];
        let edge_ratio = self.rng.usize(15..65);
        for i in 0..n {
            for j in (i + 1)..n {
                if self.rng.percent(edge_ratio) {
                    edges.push((i, j));
                }
            }
        }
        Stmt::ActiveVerticesConnected(vertex_exprs, edges)
    }

    fn random_graph_division_stmt(&mut self, simple_only: bool) -> Stmt {
        let num_vertices = self.rng.usize(4..8);
        let num_edges_max = if simple_only {
            self.bool_vars.len()
        } else {
            15
        };
        let num_edges = self.rng.usize(num_vertices..num_edges_max);

        let mut vertex_exprs: Vec<Option<IntExpr>> = vec![];
        if simple_only {
            let mut used_vars = vec![false; self.int_vars.len()];
            for _ in 0..num_vertices {
                if self.rng.bool() {
                    vertex_exprs.push(None);
                } else {
                    let i = self.rng.below(self.int_vars.len());
                    if used_vars[i] {
                        vertex_exprs.push(None);
                    } else {
                        used_vars[i] = true;
                        let v = self.int_vars[i].expr();
                        vertex_exprs.push(Some(v));
                    }
                }
            }
        } else {
            for _ in 0..num_vertices {
                if self.rng.bool() {
                    vertex_exprs.push(None);
                } else {
                    let v = self.rng.choose(self.int_vars).expr();
                    vertex_exprs.push(Some(v));
                }
            }
        }

        let mut edges = vec![];
        for _ in 0..num_edges {
            loop {
                let u = self.rng.below(num_vertices);
                let v = self.rng.below(num_vertices);
                if u != v {
                    edges.push((u, v));
                    break;
                }
            }
        }

        let mut edge_exprs: Vec<BoolExpr> = vec![];
        if simple_only {
            let mut used_vars = vec![false; self.bool_vars.len()];
            for _ in 0..num_edges {
                let idx = loop {
                    let idx = self.rng.below(self.bool_vars.len());
                    if !used_vars[idx] {
                        used_vars[idx] = true;
                        break idx;
                    }
                };
                let expr = self.bool_vars[idx].expr();
                edge_exprs.push(expr);
            }
        } else {
            for _ in 0..num_edges {
                let c = self.rng.below(self.max_complexity / 2 + 1);
                let expr = self.random_bool_expr(c);
                edge_exprs.push(expr);
            }
        }

        let opts = Default::default();

        Stmt::GraphDivision(vertex_exprs, edges, edge_exprs, opts)
    }

    #[cfg(feature = "csp-extra-constraints")]
    fn random_extension_supports_stmt(&mut self) -> Stmt {
        if self.int_vars.is_empty() {
            return Stmt::Expr(BoolExpr::Const(true));
        }
        // 1 to 3 variables in the scope
        let n = self.rng.usize(1..4).min(self.int_vars.len());
        let exprs: Vec<IntExpr> = (0..n)
            .map(|_| self.rng.choose(self.int_vars).expr())
            .collect();
        // 1 to 6 support tuples; values in -3..=3 to match int var domains
        let n_tuples = self.rng.usize(1..7);
        let mut supports = vec![];
        for _ in 0..n_tuples {
            let tuple: Vec<Option<i32>> = (0..n)
                .map(|_| {
                    if self.rng.below(5) == 0 {
                        None // wildcard
                    } else {
                        Some(self.rng.i32(-3..4))
                    }
                })
                .collect();
            supports.push(tuple);
        }
        Stmt::ExtensionSupports(exprs, supports)
    }

    fn random_bool_literal_as_expr(&mut self) -> BoolExpr {
        let expr = self.rng.choose(self.bool_vars).expr();
        if self.rng.bool() {
            expr
        } else {
            !expr
        }
    }

    fn random_bool_expr(&mut self, complexity: usize) -> BoolExpr {
        if complexity == 0 {
            return match self.rng.below(self.bool_vars.len() + 1) {
                0 => BoolExpr::Const(self.rng.bool()),
                i => self.bool_vars[i - 1].expr(),
            };
        }

        let mode = self.rng.below(7);
        match mode {
            0 => BoolExpr::Not(Box::new(self.random_bool_expr(complexity - 1))),
            1 | 2 | 3 | 4 | 5 => {
                let left_complexity = self.rng.below(complexity);
                let right_complexity = complexity - left_complexity - 1;

                let lhs = Box::new(self.random_bool_expr(left_complexity));
                let rhs = Box::new(self.random_bool_expr(right_complexity));

                match mode {
                    1 => BoolExpr::And(vec![lhs, rhs]),
                    2 => BoolExpr::Or(vec![lhs, rhs]),
                    3 => BoolExpr::Xor(lhs, rhs),
                    4 => BoolExpr::Iff(lhs, rhs),
                    5 => BoolExpr::Imp(lhs, rhs),
                    _ => unreachable!(),
                }
            }
            6 => {
                let left_complexity = self.rng.below(complexity);
                let right_complexity = complexity - left_complexity - 1;

                let op = *self.rng.choose(&[
                    CmpOp::Eq,
                    CmpOp::Ne,
                    CmpOp::Le,
                    CmpOp::Ge,
                    CmpOp::Lt,
                    CmpOp::Gt,
                ]);

                let lhs = Box::new(self.random_int_expr(left_complexity));
                let rhs = Box::new(self.random_int_expr(right_complexity));

                BoolExpr::Cmp(op, lhs, rhs)
            }
            _ => unreachable!(),
        }
    }

    fn random_int_expr(&mut self, complexity: usize) -> IntExpr {
        if complexity == 0 {
            return match self.rng.below(self.int_vars.len() + 1) {
                0 => IntExpr::Const(self.rng.i32(-3..4)),
                i => self.int_vars[i - 1].expr(),
            };
        }

        #[cfg(feature = "csp-extra-constraints")]
        let mode = self.rng.below(5);
        #[cfg(not(feature = "csp-extra-constraints"))]
        let mode = self.rng.below(4);

        match mode {
            0 => {
                let cond_complexity = self.rng.below(complexity);
                let t_complexity = self.rng.below(complexity - cond_complexity);
                let f_complexity = complexity - cond_complexity - t_complexity - 1;

                let cond = Box::new(self.random_bool_expr(cond_complexity));
                let t_expr = Box::new(self.random_int_expr(t_complexity));
                let f_expr = Box::new(self.random_int_expr(f_complexity));

                IntExpr::If(cond, t_expr, f_expr)
            }
            1 => IntExpr::Abs(Box::new(self.random_int_expr(complexity - 1))),
            2 => {
                let scale = self.rng.i32(-3..4);
                IntExpr::Linear(vec![(
                    Box::new(self.random_int_expr(complexity - 1)),
                    scale,
                )])
            }
            3 => {
                let t1_complexity = self.rng.below(complexity);
                let t2_complexity = complexity - t1_complexity - 1;

                let t1 = Box::new(self.random_int_expr(t1_complexity));
                let t2 = Box::new(self.random_int_expr(t2_complexity));

                let scale1 = self.rng.i32(-3..4);
                let scale2 = self.rng.i32(-3..4);

                IntExpr::Linear(vec![(t1, scale1), (t2, scale2)])
            }
            #[cfg(feature = "csp-extra-constraints")]
            4 => {
                let left_complexity = self.rng.below(complexity);
                let right_complexity = complexity - left_complexity - 1;

                let lhs = Box::new(self.random_int_expr(left_complexity));
                let rhs = Box::new(self.random_int_expr(right_complexity));

                IntExpr::Mul(lhs, rhs)
            }
            _ => unreachable!(),
        }
    }
}

const DEFAULT_FUZZ_PARALLELISM: usize = 4;
const FUZZ_PARALLELISM_ENV: &str = "CSPUZ_FUZZ_PARALLELISM";

fn fuzz_parallelism() -> usize {
    env::var(FUZZ_PARALLELISM_ENV)
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|v| *v > 0)
        .unwrap_or(DEFAULT_FUZZ_PARALLELISM)
}

fn generate_seeds(base_seed: u64, num_trials: usize) -> Vec<u64> {
    let mut seed_gen = Rng::new(base_seed);
    (0..num_trials).map(|_| seed_gen.next_u64()).collect()
}

fn run_fuzz_trials_parallel(base_seed: u64, num_trials: usize, config: FuzzTrialConfig) {
    if num_trials == 0 {
        return;
    }
    let queue = Arc::new(Mutex::new(VecDeque::from(generate_seeds(
        base_seed, num_trials,
    ))));
    let num_workers = fuzz_parallelism().min(num_trials);
    let mut handles = vec![];

    for _ in 0..num_workers {
        let queue = Arc::clone(&queue);
        handles.push(thread::spawn(move || loop {
            let seed = {
                let mut queue = queue.lock().unwrap();
                queue.pop_front()
            };
            let Some(seed) = seed else {
                break;
            };
            run_single_fuzz_trial(seed, config);
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }
}

#[test]
fn test_integration_fuzz_quick_assumptions() {
    let config = Config::default();
    if config.backend != Backend::Glucose {
        println!("Skipping because backend is not Glucose");
        return;
    }

    run_assumptions_fuzz_trials(100, false);
}

#[test]
#[ignore] // This test can take a long time to run
fn test_integration_fuzz_long_assumptions() {
    let config = Config::default();
    if config.backend != Backend::Glucose {
        println!("Skipping because backend is not Glucose");
        return;
    }

    run_assumptions_fuzz_trials(10000, true);
}

fn run_assumptions_fuzz_trials(num_trials: usize, long_mode: bool) {
    for (mode, graph_division_mode) in [
        (FuzzerLogEncodingMode::Never, FuzzerGraphDivisionMode::None),
        (FuzzerLogEncodingMode::Force, FuzzerGraphDivisionMode::None),
        (
            FuzzerLogEncodingMode::Never,
            FuzzerGraphDivisionMode::CppImpl,
        ),
        (
            FuzzerLogEncodingMode::Never,
            FuzzerGraphDivisionMode::RustImpl,
        ),
    ] {
        run_fuzz_trials_parallel(
            0x45df1a9872bc603e,
            num_trials,
            FuzzTrialConfig {
                mode,
                long_mode,
                graph_division_mode,
                check_mode: FuzzerCheckMode::Assumptions,
                domain_product_threshold: None,
            },
        );
    }
}

#[test]
fn test_integration_fuzz_quick_without_log_encoding() {
    run_fuzz_trials_parallel(
        0x9f6abcde12345678,
        1000,
        FuzzTrialConfig {
            mode: FuzzerLogEncodingMode::Never,
            long_mode: false,
            graph_division_mode: FuzzerGraphDivisionMode::None,
            check_mode: FuzzerCheckMode::AllAssignments,
            domain_product_threshold: None,
        },
    );
}

#[test]
fn test_integration_fuzz_quick_decomposition() {
    run_decomposition_fuzz_trials(100);
}

#[test]
#[ignore] // This test can take a long time to run
fn test_integration_fuzz_long_decomposition() {
    run_decomposition_fuzz_trials(10000);
}

fn run_decomposition_fuzz_trials(num_trials: usize) {
    run_fuzz_trials_parallel(
        0x9f6abcde12345678,
        num_trials,
        FuzzTrialConfig {
            mode: FuzzerLogEncodingMode::Never,
            // Favor linear literals with at least four terms, as required for decomposition.
            long_mode: true,
            graph_division_mode: FuzzerGraphDivisionMode::None,
            check_mode: FuzzerCheckMode::AllAssignments,
            domain_product_threshold: Some(1),
        },
    );
}

#[test]
fn test_integration_fuzz_quick_with_log_encoding() {
    run_fuzz_trials_parallel(
        0x3b1dd8e4a5f9c217,
        100,
        FuzzTrialConfig {
            mode: FuzzerLogEncodingMode::Force,
            long_mode: false,
            graph_division_mode: FuzzerGraphDivisionMode::None,
            check_mode: FuzzerCheckMode::AllAssignments,
            domain_product_threshold: None,
        },
    );
}

#[test]
fn test_integration_fuzz_quick_with_log_encoding_encode_only() {
    run_fuzz_trials_parallel(
        0x79fa3908126dbec3,
        1000,
        FuzzTrialConfig {
            mode: FuzzerLogEncodingMode::Force,
            long_mode: false,
            graph_division_mode: FuzzerGraphDivisionMode::None,
            check_mode: FuzzerCheckMode::EncodeOnly,
            domain_product_threshold: None,
        },
    );
}

#[test]
fn test_integration_fuzz_quick_graph_division_cpp() {
    run_fuzz_trials_parallel(
        0x9f6abcde12345678,
        1000,
        FuzzTrialConfig {
            mode: FuzzerLogEncodingMode::Never,
            long_mode: false,
            graph_division_mode: FuzzerGraphDivisionMode::CppImpl,
            check_mode: FuzzerCheckMode::AllAssignments,
            domain_product_threshold: None,
        },
    );
}

#[test]
fn test_integration_fuzz_quick_graph_division_rust() {
    run_fuzz_trials_parallel(
        0x9f6abcde12345678,
        1000,
        FuzzTrialConfig {
            mode: FuzzerLogEncodingMode::Never,
            long_mode: false,
            graph_division_mode: FuzzerGraphDivisionMode::RustImpl,
            check_mode: FuzzerCheckMode::AllAssignments,
            domain_product_threshold: None,
        },
    );
}

#[test]
fn test_integration_fuzz_quick_graph_division_rust_bad_seed() {
    run_single_fuzz_trial(
        8847908629569428736,
        FuzzTrialConfig {
            mode: FuzzerLogEncodingMode::Never,
            long_mode: false,
            graph_division_mode: FuzzerGraphDivisionMode::RustImpl,
            check_mode: FuzzerCheckMode::AllAssignments,
            domain_product_threshold: None,
        },
    );
}

#[test]
#[ignore] // This test can take a long time to run
fn test_integration_fuzz_long() {
    for (i, (mode, rep)) in [
        (FuzzerLogEncodingMode::Never, 100000),
        (FuzzerLogEncodingMode::Allow, 50000),
        (FuzzerLogEncodingMode::Force, 10000),
    ]
    .into_iter()
    .enumerate()
    {
        run_fuzz_trials_parallel(
            0x6ad0c8f1e2457b39 ^ i as u64,
            rep,
            FuzzTrialConfig {
                mode,
                long_mode: true,
                graph_division_mode: FuzzerGraphDivisionMode::None,
                check_mode: FuzzerCheckMode::AllAssignments,
                domain_product_threshold: None,
            },
        );
    }
}

#[test]
#[ignore] // This test can take a long time to run
fn test_integration_fuzz_long_graph_division() {
    for mode in [
        FuzzerGraphDivisionMode::CppImpl,
        FuzzerGraphDivisionMode::RustImpl,
    ] {
        run_fuzz_trials_parallel(
            0x9f6abcde12345678,
            100000,
            FuzzTrialConfig {
                mode: FuzzerLogEncodingMode::Never,
                long_mode: false,
                graph_division_mode: mode,
                check_mode: FuzzerCheckMode::AllAssignments,
                domain_product_threshold: None,
            },
        );
    }
}
