use super::*;

fn problem_for_tests() -> Problem {
    vec![
        vec![None, None, None, None, Some(4), None],
        vec![None, Some(1), Some(4), None, None, None],
        vec![None, None, None, None, Some(2), None],
        vec![None, None, None, None, None, None],
        vec![None, Some(2), None, None, Some(1), Some(3)],
        vec![Some(3), None, None, None, None, None],
    ]
}

#[test]
fn test_numlin_problem() {
    let problem = problem_for_tests();
    let ans = enumerate_answers_numlin(&problem, 3);
    assert_eq!(ans.len(), 1);
    let ans = &ans[0];
    let expected = graph::BoolGridEdgesModel {
        horizontal: util::tests::to_bool_2d([
            [1, 1, 1, 0, 1],
            [0, 0, 0, 1, 0],
            [0, 0, 1, 0, 0],
            [0, 1, 0, 1, 1],
            [1, 0, 1, 1, 0],
            [1, 1, 1, 1, 1],
        ]),
        vertical: util::tests::to_bool_2d([
            [1, 0, 0, 1, 0, 1],
            [1, 1, 1, 0, 1, 1],
            [1, 1, 0, 1, 0, 1],
            [1, 0, 1, 0, 0, 0],
            [0, 0, 0, 0, 0, 1],
        ]),
    };
    assert_eq!(ans, &expected);
}

#[test]
fn test_numlin_serializer() {
    let problem = problem_for_tests();
    let url = "https://puzz.link/p?numlin/6/6/j4h14m2n2h133k";
    util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
}

fn answer_flat(answer: &graph::BoolGridEdgesModel) -> Vec<bool> {
    let mut result = vec![];
    let height = answer.horizontal.len();
    let width = answer.horizontal[0].len() + 1;

    for y in 0..height {
        for x in 0..(width - 1) {
            result.push(answer.horizontal[y][x]);
        }
    }
    for y in 0..(height - 1) {
        for x in 0..width {
            result.push(answer.vertical[y][x]);
        }
    }

    result
}

fn answer_set(answers: Vec<graph::BoolGridEdgesModel>) -> Vec<Vec<bool>> {
    let mut result = answers.iter().map(answer_flat).collect::<Vec<_>>();
    result.sort();
    result
}

fn run_fuzz(height: usize, width: usize, seed: u64) {
    let problem =
        if let Some(problem) = instance_generator::generate_instance_by_csp(height, width, seed) {
            problem
        } else {
            return;
        };
    let expected = answer_set(enumerate_answers_numlin_impl(&problem, usize::MAX, false));
    assert_eq!(
        answer_set(enumerate_answers_numlin(&problem, usize::MAX)),
        expected
    );
    assert_eq!(
        answer_set(enumerate_with_encoding(
            &problem,
            usize::MAX,
            Encoding::PathWithFlow
        )),
        expected
    );
}

#[test]
fn test_numlin_fuzz_short() {
    for (height, width) in [(7, 8), (8, 7), (8, 8), (9, 9), (10, 10)] {
        let seed_start = height * 10000 + width * 100;
        for seed in 0..10 {
            run_fuzz(height, width, (seed_start + seed) as u64);
        }
    }
}

#[test]
#[ignore]
fn test_numlin_fuzz_long() {
    for (height, width) in [(7, 8), (8, 7), (8, 8), (9, 9), (10, 10)] {
        let seed_start = height * 100000 + width * 1000;
        for seed in 0..1000 {
            run_fuzz(height, width, (seed_start + seed) as u64);
        }
    }
}

#[test]
fn test_numlin_flow_projection() {
    // The first pair changes orientation between the two projections.
    // The shorter of the two solutions leaves most vertices unused.
    let two = vec![
        vec![None, Some(1), None, None],
        vec![Some(1), Some(2), Some(2), None],
        vec![None, None, None, None],
    ];
    for limit in 0..=1 {
        assert_eq!(
            enumerate_with_encoding(&two, limit, Encoding::PathWithFlow).len(),
            limit
        );
    }
    let crossed = vec![
        vec![Some(1), None, Some(2)],
        vec![None, None, None],
        vec![Some(2), None, Some(1)],
    ];
    let sparse = vec![
        vec![Some(0), None, None],
        vec![None, None, None],
        vec![None, None, Some(0)],
    ];
    for (problem, count) in [(two, 2), (crossed, 0), (sparse, 1)] {
        let solve = |encoding| answer_set(enumerate_with_encoding(&problem, usize::MAX, encoding));
        let answers = solve(Encoding::PathWithFlow);
        assert_eq!(answers.len(), count);
        assert_eq!(answers, solve(Encoding::Reference));
        assert_eq!(answers, solve(Encoding::Path));
        assert_eq!(enumerate_answers_numlin(&problem, 2).len(), count);
    }
}

#[test]
fn test_numlin_flow_with_custom_encoding_defaults() {
    let mut problem = vec![vec![None; 4]; 4];
    problem[0][0] = Some(1);
    problem[0][1] = Some(1);
    let expected = enumerate_with_encoding(&problem, 2, Encoding::Path);
    let default = Config::default();
    for config in [
        Config {
            domain_product_threshold: 8,
            ..default
        },
        Config {
            force_use_log_encoding: true,
            ..default
        },
    ] {
        Config::set_default(config);
        let answers = enumerate_with_encoding(&problem, 2, Encoding::PathWithFlow);
        Config::set_default(default);
        assert_eq!(answers, expected);
    }
}

#[test]
fn test_numlin_corner_chain_ending_at_clue() {
    // The first two pairs can turn at (0, 0) and (1, 1) because the
    // chain ends at (2, 2). Mirror to exercise both downward turns.
    let mut problem = vec![
        vec![None, Some(1), None, None],
        vec![Some(1), None, Some(2), None],
        vec![None, Some(2), Some(3), Some(3)],
    ];
    for x in [0, 3] {
        let expected = enumerate_with_encoding(&problem, usize::MAX, Encoding::Reference);
        assert!(expected.iter().any(|a| a.vertical[0][x]));
        let actual = enumerate_with_encoding(&problem, usize::MAX, Encoding::PathWithFlow);
        assert_eq!(answer_set(actual), answer_set(expected));
        for row in &mut problem {
            row.reverse();
        }
    }
}

#[test]
fn test_numlin_detour_wedge() {
    // Isolate the new clauses on a length-four U in all four orientations.
    // A clue at depth two permits the U, a clue outside the wedge does not.
    for horizontal in [true, false] {
        for positive in [true, false] {
            for depth in [1, 2] {
                for clue in [None, Some(1), Some(2)] {
                    if depth == 1 && clue.is_some() {
                        continue;
                    }
                    let (h, w) = if horizontal {
                        (depth + 1, 5)
                    } else {
                        (5, depth + 1)
                    };
                    let mut problem = vec![vec![None; w]; h];
                    let pos = |i, j| if horizontal { (j, i) } else { (i, j) };
                    if let Some(i) = clue {
                        let (y, x) = pos(i, if positive { depth } else { 0 });
                        problem[y][x] = Some(1);
                    }
                    let mut solver = Solver::new();
                    let lines = graph::GridEdges::new(&mut solver, (h - 1, w - 1));
                    forbid_empty_detours(&mut solver, &problem, &lines);
                    let (along, across) = if horizontal {
                        (&lines.horizontal, &lines.vertical)
                    } else {
                        (&lines.vertical, &lines.horizontal)
                    };
                    for i in 0..4 {
                        solver.add_expr(along.at(pos(i, if positive { 0 } else { depth })));
                    }
                    for i in [0, 4] {
                        solver.add_expr(across.at(pos(i, if positive { 0 } else { depth - 1 })));
                    }
                    assert_eq!(solver.solve().is_some(), clue == Some(2));
                }
            }
        }
    }
}

#[test]
fn test_numlin_nested_detours() {
    // The inner pair of 3s allows both surrounding paths to turn back.
    let problem = deserialize_problem("https://puzz.link/p?numlin/6/3/l1j1g2332g").unwrap();
    let expected = enumerate_with_encoding(&problem, usize::MAX, Encoding::Reference);
    assert_eq!(expected.len(), 1);
    assert!(expected[0].horizontal[0].iter().all(|&v| v));
    let actual = enumerate_with_encoding(&problem, usize::MAX, Encoding::PathWithFlow);
    assert_eq!(answer_set(actual), answer_set(expected));
}

#[test]
fn test_numlin_flow_without_pairs() {
    // No heights are created. The empty edge pattern is the only answer.
    let problem = vec![vec![None; 4]; 4];
    let answers = enumerate_with_encoding(&problem, 2, Encoding::PathWithFlow);
    assert_eq!(answers.len(), 1);
    assert!(answer_flat(&answers[0]).iter().all(|&line| !line));
}

#[test]
fn test_numlin_flow_thin_boards() {
    let row = vec![Some(1), None, None, Some(1)];
    let column = row.iter().map(|&v| vec![v]).collect::<Vec<_>>();
    for problem in [vec![row], column] {
        let answers = enumerate_with_encoding(&problem, 2, Encoding::PathWithFlow);
        assert_eq!(answers.len(), 1);
        assert_eq!(answer_flat(&answers[0]), vec![true; 3]);
    }
}

// All fifteen paths have to cross each vertical cut, using its full capacity.
#[test]
fn test_numlin_saturated_cuts() {
    let mut problem = vec![vec![None; 15]; 15];
    for y in 0..15 {
        problem[y][0] = Some(y as i32 + 1);
        problem[y][14] = Some(y as i32 + 1);
    }
    let answers = enumerate_answers_numlin(&problem, 2);
    assert_eq!(answers.len(), 1);
    assert!(answers[0].horizontal.iter().flatten().all(|&v| v));
    assert!(answers[0].vertical.iter().flatten().all(|&v| !v));
}
