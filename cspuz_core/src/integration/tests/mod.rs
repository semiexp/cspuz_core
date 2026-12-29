use crate::csp::*;
use crate::domain::Domain;
use crate::integration::*;
use crate::propagators::graph_division::GraphDivisionOptions;
use crate::sat::Backend;

struct IntegrationTester<'a> {
    original_constr: Vec<Stmt>,
    solver: IntegratedSolver<'a>,
}

impl<'a> IntegrationTester<'a> {
    fn new() -> IntegrationTester<'a> {
        IntegrationTester {
            original_constr: vec![],
            solver: IntegratedSolver::new(),
        }
    }

    fn with_config(config: Config) -> IntegrationTester<'a> {
        IntegrationTester {
            original_constr: vec![],
            solver: IntegratedSolver::with_config(config),
        }
    }

    fn new_bool_var(&mut self) -> BoolVar {
        self.solver.new_bool_var()
    }

    fn new_int_var(&mut self, domain: Domain) -> IntVar {
        self.solver.new_int_var(domain.clone())
    }

    fn new_int_var_from_list(&mut self, domain_list: Vec<i32>) -> IntVar {
        self.solver.new_int_var_from_list(domain_list)
    }

    fn add_expr(&mut self, expr: BoolExpr) {
        self.add_constraint(Stmt::Expr(expr));
    }

    fn add_constraint(&mut self, stmt: Stmt) {
        let cloned = crate::csp::test_utils::clone_stmt(&stmt);
        self.original_constr.push(cloned);
        self.solver.add_constraint(stmt);
    }

    fn check(self) -> bool {
        self.check_internal(false)
    }

    fn check_internal(self, no_panic: bool) -> bool {
        let mut expected = crate::csp::test_utils::csp_all_assignments(&self.solver.csp);
        expected.sort();

        let mut actual = self.solver.enumerate_valid_assignments();
        actual.sort();

        if !no_panic {
            assert_eq!(actual, expected);
        }

        actual == expected
    }
}

#[test]
fn test_integration_empty_or() {
    for use_constant_folding in [true, false] {
        let mut solver = IntegratedSolver::with_config(Config {
            use_constant_folding,
            ..Config::default()
        });
        solver.add_expr(BoolExpr::Or(vec![]));

        // An empty disjunction is false, so asserting it must be unsatisfiable.
        assert!(
            solver.solve().is_none(),
            "empty OR must be unsatisfiable (use_constant_folding={use_constant_folding})"
        );
    }
}

#[test]
fn test_integration_answer_iter_empty_keys() {
    for use_constant_folding in [true, false] {
        let solver = IntegratedSolver::with_config(Config {
            use_constant_folding,
            ..Config::default()
        });
        let mut answers = solver.answer_iter(&[], &[]);

        assert!(answers.next().is_some());
        // Excluding the empty assignment adds an empty OR. Check only the next
        // answer so a regression fails instead of collecting answers forever.
        assert!(
            answers.next().is_none(),
            "empty assignment must be enumerated only once (use_constant_folding={use_constant_folding})"
        );
    }
}

#[test]
fn test_integration_simple_logic1() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    solver.add_expr(x.expr() | y.expr());
    solver.add_expr(x.expr() | !y.expr());
    solver.add_expr(!x.expr() | !y.expr());

    let model = solver.solve();
    assert!(model.is_some());
    let model = model.unwrap();
    assert_eq!(model.get_bool(x), true);
    assert_eq!(model.get_bool(y), false);
}

#[test]
fn test_integration_simple_logic2() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    solver.add_expr(x.expr() ^ y.expr());
    solver.add_expr(x.expr().iff(y.expr()));

    let model = solver.solve();
    assert!(model.is_none());
}

#[test]
fn test_integration_simple_logic3() {
    let mut solver = IntegratedSolver::new();

    let v = solver.new_bool_var();
    let w = solver.new_bool_var();
    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    let z = solver.new_bool_var();
    solver.add_expr(v.expr() ^ w.expr());
    solver.add_expr(w.expr() ^ x.expr());
    solver.add_expr(x.expr() ^ y.expr());
    solver.add_expr(y.expr() ^ z.expr());
    solver.add_expr(z.expr() | v.expr());

    let model = solver.solve();
    assert!(model.is_some());
    let model = model.unwrap();
    assert_eq!(model.get_bool(v), true);
    assert_eq!(model.get_bool(w), false);
    assert_eq!(model.get_bool(x), true);
    assert_eq!(model.get_bool(y), false);
    assert_eq!(model.get_bool(z), true);
}

#[test]
fn test_integration_simple_logic4() {
    let mut solver = IntegratedSolver::new();

    let v = solver.new_bool_var();
    let w = solver.new_bool_var();
    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    let z = solver.new_bool_var();
    solver.add_expr(v.expr() ^ w.expr());
    solver.add_expr(w.expr() ^ x.expr());
    solver.add_expr(x.expr() ^ y.expr());
    solver.add_expr(y.expr() ^ z.expr());
    solver.add_expr(z.expr() ^ v.expr());

    let model = solver.solve();
    assert!(model.is_none());
}

#[test]
fn test_integration_simple_linear1() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(0, 2));
    let b = solver.new_int_var(Domain::range(0, 2));
    solver.add_expr((a.expr() + b.expr()).ge(IntExpr::Const(3)));
    solver.add_expr(a.expr().gt(b.expr()));

    let model = solver.solve();
    assert!(model.is_some());
    let model = model.unwrap();
    assert_eq!(model.get_int(a), 2);
    assert_eq!(model.get_int(b), 1);
}

#[test]
fn test_integration_simple_linear2() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(1, 4));
    let b = solver.new_int_var(Domain::range(1, 4));
    let c = solver.new_int_var(Domain::range(1, 4));
    solver.add_expr((a.expr() + b.expr() + c.expr()).ge(IntExpr::Const(9)));
    solver.add_expr(a.expr().gt(b.expr()));
    solver.add_expr(b.expr().gt(c.expr()));

    let model = solver.solve();
    assert!(model.is_some());
    let model = model.unwrap();
    assert_eq!(model.get_int(a), 4);
    assert_eq!(model.get_int(b), 3);
    assert_eq!(model.get_int(c), 2);
}

#[test]
fn test_integration_simple_linear3() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(3, 4));
    let b = solver.new_int_var(Domain::range(1, 2));
    let c = solver.new_int_var(Domain::range(1, 2));
    solver.add_expr(a.expr().ne(b.expr() + c.expr()));
    solver.add_expr(b.expr().gt(c.expr()));

    let model = solver.solve();
    assert!(model.is_some());
    let model = model.unwrap();
    assert_eq!(model.get_int(a), 4);
    assert_eq!(model.get_int(b), 2);
    assert_eq!(model.get_int(c), 1);
}

#[test]
fn test_integration_simple_linear4() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(1, 2));
    let b = solver.new_int_var(Domain::range(1, 2));
    let c = solver.new_int_var(Domain::range(1, 2));
    solver.add_expr(a.expr().ne(b.expr()));
    solver.add_expr(b.expr().ne(c.expr()));
    solver.add_expr(c.expr().ne(a.expr()));

    let model = solver.solve();
    assert!(model.is_none());
}

#[test]
fn test_integration_simple_linear5() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(1, 2));
    let b = solver.new_int_var(Domain::range(1, 2));
    let c = solver.new_int_var(Domain::range(1, 2));
    solver.add_expr(a.expr().ne(b.expr()));
    solver.add_expr(b.expr().ne(c.expr()));
    solver.add_expr(c.expr().ne(a.expr()) | (a.expr() + c.expr()).eq(b.expr()));

    let model = solver.solve();
    assert!(model.is_some());
    let model = model.unwrap();
    assert_eq!(model.get_int(a), 1);
    assert_eq!(model.get_int(b), 2);
    assert_eq!(model.get_int(c), 1);
}

#[test]
fn test_integration_simple_alldifferent() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(1, 2));
    let b = solver.new_int_var(Domain::range(1, 2));
    let c = solver.new_int_var(Domain::range(1, 2));
    solver.add_constraint(Stmt::AllDifferent(vec![a.expr(), b.expr(), c.expr()]));

    let model = solver.solve();
    assert!(model.is_none());
}

#[test]
fn test_integration_unused_bool() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    let z = solver.new_bool_var();
    solver.add_expr(y.expr() | z.expr());

    let model = solver.solve();
    assert!(model.is_some());
    let model = model.unwrap();
    let _ = model.get_bool(x);
    let _ = model.get_bool(y);
    let _ = model.get_bool(z);
}

#[test]
fn test_integration_unused_int() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(0, 2));
    let b = solver.new_int_var(Domain::range(0, 2));
    let c = solver.new_int_var(Domain::range(0, 2));
    solver.add_expr(a.expr().gt(b.expr()));

    let model = solver.solve();
    assert!(model.is_some());
    let model = model.unwrap();
    let _ = model.get_int(a);
    let _ = model.get_int(b);
    let _ = model.get_int(c);
}

#[test]
fn test_integration_unused_then_used_bool() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    let z = solver.new_bool_var();
    solver.add_expr(y.expr() | z.expr());

    {
        let model = solver.solve();
        assert!(model.is_some());
        let model = model.unwrap();
        let _ = model.get_bool(x);
        let _ = model.get_bool(y);
        let _ = model.get_bool(z);
    }

    solver.add_expr(!x.expr());
    {
        let model = solver.solve();
        assert!(model.is_some());
        let model = model.unwrap();
        assert_eq!(model.get_bool(x), false);
    }

    solver.add_expr(x.expr() | !(y.expr() | z.expr()));
    let model = solver.solve();
    assert!(model.is_none());
}

#[test]
fn test_integration_solve_twice() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    solver.add_expr((x.expr() ^ BoolExpr::Const(false)) | (y.expr() ^ BoolExpr::Const(true)));

    {
        let model = solver.solve();
        assert!(model.is_some());
    }

    solver.add_expr(x.expr() ^ y.expr());
    {
        let model = solver.solve();
        assert!(model.is_some());
    }
}

#[test]
fn test_integration_solve_twice_propagation() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    solver.add_expr(x.expr() | y.expr());

    {
        let model = solver.solve();
        assert!(model.is_some());
    }

    solver.add_expr(!x.expr());
    {
        let model = solver.solve();
        assert!(model.is_some());
    }

    solver.add_expr(!y.expr());
    {
        let model = solver.solve();
        assert!(model.is_none());
    }
}

#[test]
fn test_integration_bool_lit_after_decomposition() {
    let mut config = Config::default();
    config.domain_product_threshold = 1;
    let mut solver = IntegratedSolver::with_config(config);

    let x = solver.new_bool_var();

    let a = solver.new_int_var(Domain::range(0, 5));
    let b = solver.new_int_var(Domain::range(0, 5));
    let c = solver.new_int_var(Domain::range(0, 5));
    let d = solver.new_int_var(Domain::range(0, 5));
    let e = solver.new_int_var(Domain::range(0, 5));

    solver.add_expr(
        x.expr()
            .imp((a.expr() + b.expr() + c.expr() + d.expr()).le(e.expr())),
    );
    solver.add_expr(x.expr().imp(a.expr().ge(IntExpr::Const(4))));
    solver.add_expr(x.expr().imp(b.expr().ge(IntExpr::Const(4))));
    solver.add_expr((!x.expr()).imp(a.expr().ge(IntExpr::Const(4))));
    solver.add_expr((!x.expr()).imp(b.expr().ge(IntExpr::Const(4))));
    solver.add_expr((!x.expr()).imp(c.expr().ge(IntExpr::Const(4))));
    solver.add_expr((!x.expr()).imp(d.expr().ge(IntExpr::Const(4))));
    solver.add_expr((!x.expr()).imp(e.expr().ge(IntExpr::Const(4))));

    let res = solver.solve();
    assert!(res.is_some());
    let res = res.unwrap();
    assert_eq!(res.get_bool(x), false);
}

#[test]
fn test_integration_csp_optimization1() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    solver.add_expr(x.expr() & !y.expr());

    let res = solver.solve();
    assert!(res.is_some());
    let res = res.unwrap();
    assert_eq!(res.get_bool(x), true);
    assert_eq!(res.get_bool(y), false);
}

#[test]
fn test_integration_csp_optimization2() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    solver.add_expr(x.expr() | x.expr());
    solver.add_expr(!x.expr());

    let res = solver.solve();
    assert!(res.is_none());
}

#[test]
fn test_integration_csp_optimization3() {
    let mut solver = IntegratedSolver::new();

    let mut vars = vec![];
    let mut coefs = vec![];
    for _ in 0..15 {
        let v = solver.new_bool_var();
        vars.push(v);
        coefs.push((
            Box::new(v.expr().ite(IntExpr::Const(1), IntExpr::Const(0))),
            1,
        ));
    }
    solver.add_expr(vars[0].expr());
    solver.add_expr(IntExpr::Linear(coefs).eq(IntExpr::Const(0)));

    let res = solver.solve();
    assert!(res.is_none());
}

#[test]
fn test_integration_irrefutable_empty_keys() {
    for use_constant_folding in [true, false] {
        let solver = IntegratedSolver::with_config(Config {
            use_constant_folding,
            ..Config::default()
        });

        // Refuting the initial empty assignment adds an empty OR, which must
        // make the problem unsatisfiable and terminate the search.
        let facts = solver
            .decide_irrefutable_facts(&[], &[])
            .expect("a satisfiable problem with no keys must have empty irrefutable facts");
        assert_eq!(facts.bool_iter().count(), 0);
        assert_eq!(facts.int_iter().count(), 0);
    }
}

#[test]
fn test_integration_irrefutable_logic1() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    let z = solver.new_bool_var();
    solver.add_expr(x.expr() | y.expr());
    solver.add_expr(y.expr() | z.expr());
    solver.add_expr(!(x.expr() & z.expr()));

    let res = solver.decide_irrefutable_facts(&[x, y, z], &[]);
    assert!(res.is_some());
    let res = res.unwrap();
    assert_eq!(res.get_bool(x), None);
    assert_eq!(res.get_bool(y), Some(true));
    assert_eq!(res.get_bool(z), None);
}

#[test]
fn test_integration_irrefutable_complex1() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let a = solver.new_int_var(Domain::range(0, 2));
    let b = solver.new_int_var(Domain::range(0, 2));
    solver.add_expr(x.expr().ite(a.expr(), b.expr()).eq(a.expr()));
    solver.add_expr(a.expr().ne(b.expr()));

    let res = solver.decide_irrefutable_facts(&[x], &[a, b]);
    assert!(res.is_some());
    let res = res.unwrap();
    assert_eq!(res.get_bool(x), Some(true));
    assert_eq!(res.get_int(a), None);
    assert_eq!(res.get_int(b), None);
}

#[test]
fn test_integration_irrefutable_complex2() {
    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let a = solver.new_int_var(Domain::range(0, 2));
    let b = solver.new_int_var(Domain::range(0, 2));
    let c = solver.new_int_var(Domain::range(0, 2));
    solver.add_expr(
        x.expr()
            .ite(a.expr(), b.expr())
            .lt(c.expr() - IntExpr::Const(1)),
    );
    solver.add_expr(a.expr().ne(b.expr()));

    let res = solver.decide_irrefutable_facts(&[x], &[a, b, c]);
    assert!(res.is_some());
    let res = res.unwrap();
    assert_eq!(res.get_bool(x), None);
    assert_eq!(res.get_int(a), None);
    assert_eq!(res.get_int(b), None);
    assert_eq!(res.get_int(c), Some(2));
}

#[test]
fn test_integration_irrefutable_many_terms() {
    let mut solver = IntegratedSolver::new();

    let mut ivars = vec![];
    for _ in 0..30 {
        ivars.push(solver.new_int_var(Domain::range(0, 1)));
    }
    solver.add_expr(
        IntExpr::Linear(ivars.iter().map(|v| (Box::new(v.expr()), 1)).collect())
            .ge(IntExpr::Const(10)),
    );

    let x = solver.new_bool_var();
    solver.add_expr(
        IntExpr::Linear(ivars.iter().map(|v| (Box::new(v.expr()), 1)).collect())
            .ge(IntExpr::Const(9))
            .iff(x.expr()),
    );

    let res = solver.decide_irrefutable_facts(&[x], &ivars);
    assert!(res.is_some());
    let res = res.unwrap();
    assert_eq!(res.get_bool(x), Some(true));
    assert_eq!(res.get_int(ivars[0]), None);
}

#[test]
fn test_integration_irrefutable_alldifferent() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(1, 3));
    let b = solver.new_int_var(Domain::range(1, 3));
    let c = solver.new_int_var(Domain::range(1, 3));
    let d = solver.new_int_var(Domain::range(1, 4));
    solver.add_constraint(Stmt::AllDifferent(vec![
        a.expr(),
        b.expr(),
        c.expr(),
        d.expr(),
    ]));

    let res = solver.decide_irrefutable_facts(&[], &[a, b, c, d]);
    assert!(res.is_some());
    let res = res.unwrap();
    assert_eq!(res.get_int(a), None);
    assert_eq!(res.get_int(b), None);
    assert_eq!(res.get_int(c), None);
    assert_eq!(res.get_int(d), Some(4));
}

#[test]
fn test_integration_solver_iterator() {
    let mut solver = IntegratedSolver::new();

    let a = solver.new_int_var(Domain::range(1, 3));
    let b = solver.new_int_var(Domain::range(1, 3));
    let x = solver.new_bool_var();

    solver.add_expr((a.expr() + b.expr()).ge(x.expr().ite(IntExpr::Const(3), IntExpr::Const(4))));

    let mut n_ans = 0;
    for _ in solver.answer_iter(&[x], &[a, b]) {
        n_ans += 1;
    }
    assert_eq!(n_ans, 14);
}

#[test]
fn test_integration_perf_stats() {
    let perf_stats = PerfStats::new();
    let config = Config {
        record_perf_stats_thread_local: true,
        ..Config::default()
    };
    let mut solver = IntegratedSolver::with_config(config);
    solver.set_perf_stats(&perf_stats);

    let a = solver.new_int_var(Domain::range(0, 5));
    let b = solver.new_int_var(Domain::range(0, 5));
    solver.add_expr((a.expr() + b.expr()).ge(IntExpr::Const(4)));
    solver.add_expr((a.expr() - b.expr()).le(IntExpr::Const(2)));

    crate::integration::reset_thread_local_perf_stats();

    let mut propagations_prev = 0;
    let mut n_ans = 0;
    for _ in solver.answer_iter(&[], &[a, b]) {
        assert_eq!(
            perf_stats.decisions(),
            crate::integration::thread_local_perf_stats().decisions()
        );
        assert_eq!(
            perf_stats.propagations(),
            crate::integration::thread_local_perf_stats().propagations()
        );
        assert_eq!(
            perf_stats.time_sat_solver(),
            crate::integration::thread_local_perf_stats().time_sat_solver()
        );
        assert!(propagations_prev < perf_stats.propagations());
        propagations_prev = perf_stats.propagations();
        n_ans += 1;
    }
    assert_eq!(n_ans, 21);
}

#[test]
fn test_integration_seed() {
    let mut propagations = vec![];
    for i in 1..=10 {
        let perf_stats = PerfStats::new();
        let mut solver = IntegratedSolver::new();
        solver.set_perf_stats(&perf_stats);
        solver.sat.set_rnd_init_act(true);
        solver.sat.set_seed(i as f64 / 10.0);

        let a = solver.new_int_var(Domain::range(0, 5));
        let b = solver.new_int_var(Domain::range(0, 5));
        solver.add_expr((a.expr() + b.expr()).ge(IntExpr::Const(4)));
        solver.add_expr((a.expr() - b.expr()).le(IntExpr::Const(2)));

        let mut propagations_prev = 0;
        let mut n_ans = 0;
        for _ in solver.answer_iter(&[], &[a, b]) {
            assert!(propagations_prev < perf_stats.propagations());
            propagations_prev = perf_stats.propagations();
            n_ans += 1;
        }
        assert_eq!(n_ans, 21);
        propagations.push(perf_stats.propagations());
    }
    assert!(propagations.iter().any(|&p| p != propagations[0]));
}

#[test]
fn test_integration_exhaustive_bool1() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let y = tester.new_bool_var();
    let z = tester.new_bool_var();
    let w = tester.new_bool_var();
    tester.add_expr(x.expr().imp(y.expr() ^ z.expr()));
    tester.add_expr(y.expr().imp(z.expr().iff(w.expr())));

    tester.check();
}

#[test]
fn test_integration_exhaustive_linear1() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var(Domain::range(0, 2));
    let b = tester.new_int_var(Domain::range(0, 2));
    let c = tester.new_int_var(Domain::range(0, 2));
    tester.add_expr((a.expr() + b.expr() + c.expr()).ge(IntExpr::Const(3)));

    tester.check();
}

#[test]
fn test_integration_exhaustive_linear2() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var(Domain::range(0, 3));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    let d = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr((a.expr() + b.expr() + c.expr()).ge(IntExpr::Const(5)));
    tester.add_expr((b.expr() + c.expr() + d.expr()).le(IntExpr::Const(5)));

    tester.check();
}

#[test]
fn test_integration_exhaustive_linear3() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var(Domain::range(0, 4));
    let b = tester.new_int_var(Domain::range(0, 4));
    let c = tester.new_int_var(Domain::range(0, 4));
    let d = tester.new_int_var(Domain::range(0, 4));
    tester.add_expr((a.expr() * 2 - b.expr() + c.expr() * 3 + d.expr()).ge(IntExpr::Const(10)));
    tester.add_expr((a.expr() + b.expr() * 4 - c.expr() * 2 - d.expr() * 3).le(IntExpr::Const(2)));

    tester.check();
}

#[cfg(feature = "csp-extra-constraints")]
#[test]
fn test_integration_exhaustive_mul1() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var(Domain::range(-5, 5));
    let b = tester.new_int_var(Domain::range(-4, 4));
    let c = tester.new_int_var(Domain::range(-4, 4));
    let d = tester.new_int_var(Domain::range(-4, 4));
    tester.add_expr((a.expr() * b.expr()).eq(c.expr() * d.expr() + IntExpr::Const(1)));

    tester.check();
}

#[cfg(feature = "csp-extra-constraints")]
#[test]
fn test_integration_exhaustive_mul2() {
    let mut config = Config::default();
    config.force_use_log_encoding = true;
    let mut tester = IntegrationTester::with_config(config);

    let a = tester.new_int_var(Domain::range(1, 100));
    let b = tester.new_int_var(Domain::range(1, 100));
    let c = tester.new_int_var(Domain::range(1, 100));
    tester.add_expr((a.expr() * a.expr() + b.expr() * b.expr()).eq(c.expr() * c.expr()));

    tester.check();
}

#[test]
fn test_integration_exhaustive_complex1() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let y = tester.new_bool_var();
    let z = tester.new_bool_var();
    let a = tester.new_int_var(Domain::range(0, 3));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr(
        x.expr()
            .ite(a.expr(), b.expr() + c.expr())
            .eq(a.expr() - b.expr()),
    );
    tester.add_expr(a.expr().ge(y.expr().ite(b.expr(), c.expr())) ^ z.expr());

    tester.check();
}

#[test]
fn test_integration_exhaustive_complex2() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let y = tester.new_bool_var();
    let z = tester.new_bool_var();
    let a = tester.new_int_var(Domain::range(0, 3));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr(
        x.expr()
            .ite(a.expr(), b.expr() + c.expr())
            .eq(a.expr() - b.expr()),
    );
    tester.add_expr(a.expr().ge(y.expr().ite(b.expr(), c.expr())) ^ z.expr());
    tester.add_expr(x.expr());

    tester.check();
}

#[test]
fn test_integration_exhaustive_complex3() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let y = tester.new_bool_var();
    let z = tester.new_bool_var();
    let a = tester.new_int_var(Domain::range(0, 3));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr(x.expr() | (a.expr().ge(IntExpr::Const(2))));
    tester.add_expr(y.expr() | (b.expr().eq(IntExpr::Const(2))) | (c.expr().ne(IntExpr::Const(1))));
    tester.add_expr(
        (z.expr().ite(IntExpr::Const(1), IntExpr::Const(2)) + b.expr()).ge(a.expr() + c.expr()),
    );

    tester.check();
}

#[test]
fn test_integration_exhaustive_complex4() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let y = tester.new_bool_var();
    let z = tester.new_bool_var();
    let a = tester.new_int_var(Domain::range(-3, 3));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr(x.expr() | (a.expr().ge(IntExpr::Const(2))));
    tester.add_expr(y.expr() | (b.expr().eq(IntExpr::Const(2))) | (c.expr().ne(IntExpr::Const(1))));
    tester.add_expr(
        (z.expr().ite(IntExpr::Const(1), IntExpr::Const(2)) + b.expr())
            .ge(a.expr().abs() + c.expr()),
    );

    tester.check();
}

#[test]
fn test_integration_exhaustive_enumerative1() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let y = tester.new_bool_var();
    let z = tester.new_bool_var();
    let a = tester.new_int_var(Domain::range(0, 2));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr(
        x.expr().ite(IntExpr::Const(3), b.expr() + c.expr()).eq(a
            .expr()
            .ne(IntExpr::Const(2))
            .ite(IntExpr::Const(1), IntExpr::Const(3))
            - b.expr()),
    );
    tester.add_expr(
        a.expr()
            .ne(IntExpr::Const(0))
            .ite(IntExpr::Const(2), IntExpr::Const(1))
            .ge(y.expr().ite(b.expr(), c.expr()))
            ^ z.expr(),
    );
    tester.add_expr(x.expr() ^ a.expr().eq(IntExpr::Const(1)));

    tester.check();
}

#[test]
fn test_integration_exhaustive_enumerative2() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let y = tester.new_bool_var();
    let z = tester.new_bool_var();
    let a = tester.new_int_var(Domain::range(0, 2));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr(x.expr().iff(a.expr().eq(IntExpr::Const(0))));
    tester.add_expr(y.expr().iff(b.expr().ne(IntExpr::Const(1))));
    tester.add_expr(z.expr().iff(c.expr().eq(IntExpr::Const(2))));
    tester.check();
}

#[test]
fn test_integration_exhaustive_enumerative3() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var(Domain::range(0, 1));
    let b = tester.new_int_var(Domain::range(0, 1));
    let c = tester.new_int_var(Domain::range(0, 1));
    tester.add_expr(a.expr().eq(b.expr()) | b.expr().eq(c.expr()));
    tester.check();
}

#[test]
fn test_integration_exhaustive_binary1() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let a = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr(
        x.expr()
            .ite(IntExpr::Const(2), IntExpr::Const(3))
            .ge(a.expr()),
    );

    tester.check();
}

#[test]
fn test_integration_exhaustive_binary2() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let y = tester.new_bool_var();
    let z = tester.new_bool_var();
    let a = tester.new_int_var(Domain::range(0, 3));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    tester.add_expr(
        (x.expr().ite(IntExpr::Const(1), IntExpr::Const(2))
            + y.expr().ite(IntExpr::Const(2), IntExpr::Const(1)))
        .ge(a.expr() + b.expr() * 2 - c.expr()),
    );
    tester.add_expr((a.expr() + z.expr().ite(IntExpr::Const(1), IntExpr::Const(0))).le(c.expr()));
    tester.add_expr(x.expr() | z.expr());

    tester.check();
}

#[test]
fn test_integration_exhaustive_binary3() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    tester.add_expr(
        x.expr()
            .ite(IntExpr::Const(1), IntExpr::Const(0))
            .eq(IntExpr::Const(1)),
    );

    tester.check();
}

#[test]
fn test_integration_exhaustive_binary4() {
    let mut config = Config::default();
    config.direct_encoding_for_binary_vars = true;
    let mut tester = IntegrationTester::with_config(config);

    let x = tester.new_bool_var();
    tester.add_expr(
        x.expr()
            .ite(IntExpr::Const(1), IntExpr::Const(0))
            .eq(IntExpr::Const(1))
            | x.expr(),
    );

    tester.check();
}

#[test]
fn test_integration_exhaustive_alldifferent() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var(Domain::range(0, 3));
    let b = tester.new_int_var(Domain::range(0, 3));
    let c = tester.new_int_var(Domain::range(1, 4));
    tester.add_constraint(Stmt::AllDifferent(vec![a.expr(), b.expr(), c.expr()]));
    tester.add_expr((a.expr() + b.expr()).ge(c.expr()));

    tester.check();
}

#[test]
fn test_integration_unused_empty_domain_range() {
    let mut solver = IntegratedSolver::new();
    // Even an unused variable must have at least one possible value.
    solver.new_int_var(Domain::empty());

    assert!(
        solver.solve().is_none(),
        "an unused integer variable with an empty range must make the problem UNSAT"
    );
}

#[test]
fn test_integration_unused_empty_domain_list() {
    let mut solver = IntegratedSolver::new();
    solver.new_int_var(Domain::enumerative(vec![]));

    assert!(
        solver.solve().is_none(),
        "an unused integer variable with an empty domain list must make the problem UNSAT"
    );
}

#[test]
fn test_integration_unused_empty_domain_from_list() {
    for use_constant_folding in [true, false] {
        let mut solver = IntegratedSolver::with_config(Config {
            use_constant_folding,
            ..Config::default()
        });
        solver.new_int_var_from_list(vec![]);

        assert!(
            solver.solve().is_none(),
            "an empty domain list must make the problem UNSAT (use_constant_folding={use_constant_folding})"
        );
    }
}

#[test]
fn test_integration_domain_list1() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var_from_list(vec![0, 1, 2, 3, 5]);
    let b = tester.new_int_var_from_list(vec![0, 1, 3, 4, 5]);
    let c = tester.new_int_var_from_list(vec![0, 2, 3, 4, 5]);
    tester.add_constraint(Stmt::AllDifferent(vec![a.expr(), b.expr(), c.expr()]));
    tester.add_expr((a.expr() + b.expr()).ge(c.expr()));

    tester.check();
}

#[test]
fn test_integration_many_terms() {
    for c in [-3, 0, 3, 12, 13] {
        let mut config = Config::default();
        config.native_linear_encoding_terms = 0;
        config.domain_product_threshold = 2;
        let mut tester = IntegrationTester::with_config(config);

        let mut vars = vec![];
        for _ in 0..12 {
            vars.push(tester.new_int_var(Domain::range(0, 1)));
        }

        let mut expr = IntExpr::Const(0);
        for v in &vars {
            expr = expr + v.expr();
        }

        tester.add_expr(expr.ge(IntExpr::Const(c)));
        tester.check();
    }
}

#[test]
fn test_integration_many_terms_not_equal() {
    for c in [-1, 0, 1, 13, 14] {
        let mut config = Config::default();
        config.native_linear_encoding_terms = 0;
        config.domain_product_threshold = 10;
        let mut tester = IntegrationTester::with_config(config);

        let mut vars = vec![];
        for _ in 0..13 {
            vars.push(tester.new_int_var(Domain::range(0, 1)));
        }

        let mut expr = IntExpr::Const(0);
        for v in &vars {
            expr = expr + v.expr();
        }

        tester.add_expr(expr.ne(IntExpr::Const(c)));
        tester.check();
    }
}

#[cfg(feature = "csp-extra-constraints")]
#[test]
fn test_integration_exhaustive_circuit1() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var(Domain::range(0, 5));
    let b = tester.new_int_var(Domain::range(-1, 3));
    let c = tester.new_int_var(Domain::range(0, 3));
    let d = tester.new_int_var(Domain::range(1, 3));

    tester.add_constraint(Stmt::Circuit(vec![a.expr(), b.expr(), c.expr(), d.expr()]));

    tester.check();
}

#[cfg(feature = "csp-extra-constraints")]
#[test]
fn test_integration_exhaustive_circuit2() {
    let mut tester = IntegrationTester::new();

    let a = tester.new_int_var_from_list(vec![1, 2, 3, 4]);
    let b = tester.new_int_var_from_list(vec![0, 2, 3, 4]);
    let c = tester.new_int_var_from_list(vec![0, 1, 4]);
    let d = tester.new_int_var_from_list(vec![0, 2, 4]);
    let e = tester.new_int_var_from_list(vec![0, 1, 2, 3]);

    tester.add_constraint(Stmt::Circuit(vec![
        a.expr(),
        b.expr(),
        c.expr(),
        d.expr(),
        e.expr(),
    ]));

    tester.check();
}

#[cfg(feature = "csp-extra-constraints")]
#[test]
fn test_integration_exhaustive_extension_supports1() {
    for use_native in [false, true] {
        let mut config = Config::default();
        config.use_native_extension_supports = use_native;
        let mut tester = IntegrationTester::with_config(config);

        let a = tester.new_int_var_from_list(vec![0, 2, 3, 4]);
        let b = tester.new_int_var(Domain::range(0, 4));
        let c = tester.new_int_var(Domain::range(0, 4));
        let d = tester.new_int_var(Domain::range(1, 4));

        tester.add_constraint(Stmt::ExtensionSupports(
            vec![a.expr(), b.expr(), c.expr()],
            vec![
                vec![Some(0), Some(0), Some(1)],
                vec![Some(0), Some(2), Some(1)],
                vec![Some(0), Some(2), Some(3)],
                vec![Some(0), Some(3), Some(4)],
                vec![Some(1), Some(2), Some(4)],
                vec![Some(2), Some(1), Some(1)],
                vec![Some(2), Some(2), Some(2)],
                vec![Some(3), Some(3), Some(2)],
                vec![Some(4), Some(4), Some(0)],
            ],
        ));
        tester.add_constraint(Stmt::ExtensionSupports(
            vec![b.expr(), c.expr(), d.expr()],
            vec![
                vec![Some(0), None, None],
                vec![None, Some(1), None],
                vec![Some(2), None, Some(2)],
                vec![None, Some(3), Some(4)],
            ],
        ));

        tester.check();
    }
}

#[test]
fn test_integration_active_vertices_connected1() {
    let mut tester = IntegrationTester::new();

    let mut vars = vec![];
    for _ in 0..9 {
        vars.push(tester.new_bool_var().expr());
    }

    tester.add_constraint(Stmt::ActiveVerticesConnected(
        vars,
        vec![
            (0, 1),
            (1, 2),
            (3, 4),
            (4, 5),
            (6, 7),
            (7, 8),
            (0, 3),
            (1, 4),
            (2, 5),
            (3, 6),
            (4, 7),
            (5, 8),
        ],
    ));

    tester.check();
}

#[test]
fn test_integration_active_vertices_connected2() {
    for p in 0..7 {
        for q in 0..7 {
            let mut tester = IntegrationTester::new();

            let mut vars = vec![];
            for _ in 0..7 {
                vars.push(tester.new_bool_var().expr());
            }
            vars.push(vars[p].clone());
            vars.push(!vars[q].clone());

            tester.add_constraint(Stmt::ActiveVerticesConnected(
                vars,
                vec![
                    (0, 1),
                    (1, 2),
                    (3, 4),
                    (4, 5),
                    (6, 7),
                    (7, 8),
                    (0, 3),
                    (1, 4),
                    (2, 5),
                    (3, 6),
                    (4, 7),
                    (5, 8),
                ],
            ));

            tester.check();
        }
    }
}

#[test]
fn test_integration_graph_division1() {
    let mut tester = IntegrationTester::new();

    let mut vars = vec![];
    for _ in 0..12 {
        vars.push(tester.new_bool_var().expr());
    }

    let a = tester.new_int_var(Domain::range(2, 3));
    let b = tester.new_int_var(Domain::range(4, 5));

    tester.add_constraint(Stmt::GraphDivision(
        vec![
            Some(a.expr()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(b.expr()),
        ],
        vec![
            (0, 1),
            (1, 2),
            (3, 4),
            (4, 5),
            (6, 7),
            (7, 8),
            (0, 3),
            (1, 4),
            (2, 5),
            (3, 6),
            (4, 7),
            (5, 8),
        ],
        vars,
        GraphDivisionOptions::default(),
    ));

    tester.check();
}

#[test]
fn test_integration_graph_division2() {
    let mut tester = IntegrationTester::new();

    let mut vars = vec![];
    for _ in 0..10 {
        vars.push(tester.new_bool_var().expr());
    }

    tester.add_expr(vars[5].clone());
    tester.add_constraint(Stmt::GraphDivision(
        vec![None; 8],
        vec![
            (0, 1),
            (0, 3),
            (1, 2),
            (1, 4),
            (2, 5),
            (3, 4),
            (3, 6),
            (4, 5),
            (4, 7),
            (6, 7),
        ],
        vars,
        GraphDivisionOptions::default(),
    ));

    tester.check();
}

#[test]
fn test_integration_binary_var1() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let a = x.expr().ite(IntExpr::Const(1), IntExpr::Const(2));

    let y = tester.new_bool_var();
    let b = y.expr().ite(IntExpr::Const(2), IntExpr::Const(1));
    tester.add_expr(a.eq(b));

    tester.check();
}

#[test]
fn test_integration_binary_var2() {
    let mut tester = IntegrationTester::new();

    let x = tester.new_bool_var();
    let a = x.expr().ite(IntExpr::Const(1), IntExpr::Const(2));

    let y = tester.new_bool_var();
    let b = y.expr().ite(IntExpr::Const(2), IntExpr::Const(2));
    tester.add_expr(a.eq(b));

    tester.check();
}

#[test]
fn test_solve_with_decision_vars_is_scoped() {
    for backend in [
        Backend::Glucose,
        #[cfg(feature = "experimental-backend-glucose-rs")]
        Backend::GlucoseRs,
    ] {
        let mut solver = IntegratedSolver::with_config(Config {
            backend,
            ..Config::default()
        });
        let x = solver.new_bool_var();
        let y = solver.new_bool_var();
        solver.add_expr(x.expr() ^ y.expr());

        assert!(matches!(
            solver.solve_with_decision_vars(&[], &[]),
            DecisionSolveOutcome::Incomplete
        ));
        match solver.solve_with_decision_vars(&[x], &[]) {
            DecisionSolveOutcome::Sat(model) => assert_ne!(model.get_bool(x), model.get_bool(y)),
            _ => panic!("deciding x should determine y"),
        }
        assert!(matches!(
            solver.solve_with_decision_vars(&[], &[]),
            DecisionSolveOutcome::Incomplete
        ));
        let model = solver.solve().unwrap();
        assert_ne!(model.get_bool(x), model.get_bool(y));

        solver.add_expr(x.expr().iff(y.expr()));
        assert!(matches!(
            solver.solve_with_decision_vars(&[], &[]),
            DecisionSolveOutcome::Incomplete
        ));
        assert!(matches!(
            solver.solve_with_decision_vars(&[y], &[]),
            DecisionSolveOutcome::Unsat
        ));
    }
}

#[test]
fn test_solve_with_decision_vars_unassigned_auxiliary() {
    let mut solver = IntegratedSolver::with_config(Config {
        use_constant_folding: false,
        ..Config::default()
    });
    let [a, b, c, d] = std::array::from_fn(|_| solver.new_bool_var());
    // Both branches hold, so propagation leaves the auxiliary selector undetermined.
    solver.add_expr((a.expr() & b.expr()) | (c.expr() & d.expr()));
    for var in [a, b, c, d] {
        solver.add_expr(var.expr());
    }
    assert!(matches!(
        solver.solve_with_decision_vars(&[a, b, c, d], &[]),
        DecisionSolveOutcome::Incomplete
    ));
    assert!(solver.solve().is_some());
}

#[test]
fn test_solve_with_decision_vars_int_encodings() {
    for (use_direct_encoding, force_use_log_encoding) in [
        (true, false),
        (false, false),
        #[cfg(feature = "csp-extra-constraints")]
        (false, true),
    ] {
        let mut solver = IntegratedSolver::with_config(Config {
            use_direct_encoding,
            force_use_log_encoding,
            ..Config::default()
        });
        let x = solver.new_int_var(Domain::range(0, 7));
        let b = solver.new_bool_var();
        solver.add_expr(b.expr().iff(x.expr().eq(IntExpr::Const(3))));
        assert!(matches!(
            solver.solve_with_decision_vars(&[], &[]),
            DecisionSolveOutcome::Incomplete
        ));
        match solver.solve_with_decision_vars(&[], &[x]) {
            DecisionSolveOutcome::Sat(model) => {
                assert_eq!(model.get_bool(b), model.get_int(x) == 3)
            }
            _ => panic!("deciding x should determine b"),
        }
    }
}

#[test]
fn test_solve_with_decision_vars_fixed_unused_and_merged() {
    let mut solver = IntegratedSolver::with_config(Config {
        merge_equivalent_variables: true,
        ..Config::default()
    });
    let fixed = solver.new_bool_var();
    let unused = solver.new_int_var(Domain::range(2, 5));
    solver.add_expr(fixed.expr());
    assert!(matches!(
        solver.solve_with_decision_vars(&[], &[]),
        DecisionSolveOutcome::Sat(_)
    ));

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    solver.add_expr(x.expr() ^ y.expr());
    solver.add_prenormalize_var(x);
    match solver.solve_with_decision_vars(&[fixed, y, y], &[unused]) {
        DecisionSolveOutcome::Sat(model) => {
            assert!(model.get_bool(fixed));
            assert_ne!(model.get_bool(x), model.get_bool(y));
            assert!((2..=5).contains(&model.get_int(unused)));
        }
        _ => panic!("deciding the alias should determine x"),
    }
}

#[test]
fn test_integration_solve_with_assumptions_simple() {
    let config = Config::default();
    if config.backend != Backend::Glucose {
        println!("Skipping because backend is not Glucose");
        return;
    }

    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();

    let fixed = solver.new_bool_var();
    solver.add_expr(fixed.expr());
    solver.add_expr(x.expr() | y.expr());

    assert!(matches!(
        solver.solve_with_assumptions(&[]),
        SolverOutcome::Sat(_)
    ));
    assert!(matches!(
        solver.solve_with_assumptions(&[(x, false)]),
        SolverOutcome::Sat(_)
    ));
    assert!(matches!(
        solver.solve_with_assumptions(&[(y, false)]),
        SolverOutcome::Sat(_)
    ));

    {
        let res = solver.solve_with_assumptions(&[(fixed, true), (x, false), (y, false)]);
        if let SolverOutcome::Unsat { assumption_indices } = res {
            assert_eq!(assumption_indices.len(), 2);
            assert!(assumption_indices.contains(&1));
            assert!(assumption_indices.contains(&2));
        } else {
            panic!();
        }
    }
    assert!(matches!(
        solver.solve_with_assumptions(&[(x, true), (fixed, false)]),
        SolverOutcome::Unsat { assumption_indices } if assumption_indices == [1]
    ));

    assert!(matches!(
        solver.solve_with_assumptions(&[]),
        SolverOutcome::Sat(_)
    ));
    assert!(matches!(
        solver.solve_with_assumptions(&[(x, false)]),
        SolverOutcome::Sat(_)
    ));
    assert!(matches!(
        solver.solve_with_assumptions(&[(y, false)]),
        SolverOutcome::Sat(_)
    ));
}

#[test]
fn test_integration_solve_with_assumptions_unconverted_vars() {
    let config = Config::default();
    if config.backend != Backend::Glucose {
        println!("Skipping because backend is not Glucose");
        return;
    }

    let mut solver = IntegratedSolver::new();

    let x = solver.new_bool_var();
    let y = solver.new_bool_var();
    let z = solver.new_bool_var();

    solver.add_expr(x.expr() | y.expr());

    assert!(matches!(
        solver.solve_with_assumptions(&[]),
        SolverOutcome::Sat(_)
    ));
    assert!(matches!(
        solver.solve_with_assumptions(&[(x, false)]),
        SolverOutcome::Sat(_)
    ));
    assert!(matches!(
        solver.solve_with_assumptions(&[(y, false)]),
        SolverOutcome::Sat(_)
    ));
    assert!(matches!(
        solver.solve_with_assumptions(&[(z, false)]),
        SolverOutcome::Sat(_)
    ));

    {
        let res = solver.solve_with_assumptions(&[(z, true), (z, false)]);
        if let SolverOutcome::Unsat { assumption_indices } = res {
            assert_eq!(assumption_indices.len(), 2);
            assert!(assumption_indices.contains(&0));
            assert!(assumption_indices.contains(&1));
        } else {
            panic!();
        }
    }

    assert!(matches!(
        solver.solve_with_assumptions(&[(z, false)]),
        SolverOutcome::Sat(_)
    ));
    assert!(matches!(
        solver.solve_with_assumptions(&[(z, true)]),
        SolverOutcome::Sat(_)
    ));
}

#[test]
fn test_integration_incremental_decomposition_of_direct_eq_ne() {
    for is_ne in [false, true] {
        let mut solver = IntegratedSolver::new();

        let a = solver.new_int_var(Domain::range(0, 9));
        let b = solver.new_int_var(Domain::range(0, 9));
        let c = solver.new_int_var(Domain::range(0, 9));
        let d = solver.new_int_var(Domain::range(0, 9));

        solver.add_expr(a.expr().eq(b.expr()));
        solver.add_expr(c.expr().eq(d.expr()));

        assert!(solver.solve().is_some());

        let expr = a.expr() + b.expr() + c.expr() + d.expr();
        if is_ne {
            solver.add_expr(expr.ne(IntExpr::Const(2)));
        } else {
            solver.add_expr(expr.eq(IntExpr::Const(2)));
        }

        let mut n_pat_expected = 0;
        for va in 0..=9 {
            for vc in 0..=9 {
                let sum = va + va + vc + vc;
                if is_ne {
                    if sum != 2 {
                        n_pat_expected += 1;
                    }
                } else {
                    if sum == 2 {
                        n_pat_expected += 1;
                    }
                }
            }
        }

        let mut n_pat_actual = 0;
        for ans in solver.answer_iter(&[], &[a, b, c, d]) {
            let sum = ans.get_int(a).unwrap()
                + ans.get_int(b).unwrap()
                + ans.get_int(c).unwrap()
                + ans.get_int(d).unwrap();
            n_pat_actual += 1;
            if is_ne {
                assert_ne!(sum, 2);
            } else {
                assert_eq!(sum, 2);
            }
        }
        assert_eq!(n_pat_actual, n_pat_expected);
    }
}

#[test]
fn test_integration_native_order_with_one_residual_clause() {
    let mut solver = IntegratedSolver::with_config(Config {
        domain_product_threshold: 16,
        ..Config::default()
    });

    let a = solver.new_int_var(Domain::range(0, 1));
    let b = solver.new_int_var(Domain::range(0, 1));
    let c = solver.new_int_var(Domain::range(0, 1));
    let d = solver.new_int_var(Domain::range(0, 1));
    let e = solver.new_int_var(Domain::range(0, 1));

    let sum = a.expr() + b.expr() + c.expr() + d.expr() + e.expr();
    solver.add_expr(sum.ge(IntExpr::Const(1)));

    assert!(solver.encode());
    assert_eq!(solver.answer_iter(&[], &[a, b, c, d, e]).count(), 31);
}

mod fuzz;
