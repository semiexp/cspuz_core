use crate::util;
use cspuz_rs::serializer::{
    problem_to_url_with_context_pzprxs, url_to_problem, Combinator, Context, ContextBasedGrid, Map,
    MultiDigit, Size,
};
use cspuz_rs::solver::{Solver, FALSE};

pub fn solve_ruleofthree(
    is_invalid: &[Vec<bool>],
) -> Option<(Vec<Vec<Option<bool>>>, Vec<Vec<Option<bool>>>)> {
    let (h, w) = util::infer_shape(is_invalid);

    let mut solver = Solver::new();
    let horizontal = &solver.bool_var_2d((h, w));
    let vertical = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(horizontal);
    solver.add_answer_key_bool(vertical);

    let is_cross = horizontal & vertical;
    for y in 0..h {
        for x in 0..w {
            if is_invalid[y][x] {
                solver.add_expr(!horizontal.at((y, x)));
                solver.add_expr(!vertical.at((y, x)));
            } else {
                solver.add_expr(horizontal.at((y, x)) | vertical.at((y, x)));
            }

            for (line, (dy, dx)) in [(horizontal, (0, 1)), (vertical, (1, 0))] {
                // Every maximal run of bars has exactly three cells.
                let is_start = line.at((y, x)) & !line.at_offset((y, x), (-dy, -dx), FALSE);
                solver.add_expr(is_start.imp(
                    line.at_offset((y, x), (dy, dx), FALSE)
                        & line.at_offset((y, x), (2 * dy, 2 * dx), FALSE)
                        & !line.at_offset((y, x), (3 * dy, 3 * dx), FALSE),
                ));
            }

            if y > 0 {
                solver.add_expr(!(is_cross.at((y, x)) & is_cross.at((y - 1, x))));
            }
            if x > 0 {
                solver.add_expr(!(is_cross.at((y, x)) & is_cross.at((y, x - 1))));
            }
        }
    }

    solver
        .irrefutable_facts()
        .map(|f| (f.get(horizontal), f.get(vertical)))
}

type Problem = Vec<Vec<bool>>;

fn combinator() -> impl Combinator<Problem> {
    Size::new(ContextBasedGrid::new(Map::new(
        MultiDigit::new(2, 5),
        |x: bool| Some(if x { 1 } else { 0 }),
        |n: i32| Some(n == 1),
    )))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    problem_to_url_with_context_pzprxs(
        combinator(),
        "ruleofthree",
        problem.clone(),
        &Context::sized(problem.len(), problem[0].len()),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["ruleofthree"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        crate::util::tests::to_bool_2d([
            [0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 0, 0, 0, 0, 0],
            [0, 1, 1, 0, 0, 0],
        ])
    }

    #[test]
    fn test_ruleofthree_problem() {
        let problem = problem_for_tests();
        let ans = solve_ruleofthree(&problem);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected_horizontal = crate::util::tests::to_option_bool_2d([
            [1, 1, 1, 0, 0, 0],
            [0, 1, 1, 1, 0, 0],
            [0, 0, 0, 0, 0, 0],
            [0, 0, 1, 1, 1, 0],
            [0, 0, 0, 1, 1, 1],
        ]);
        let expected_vertical = crate::util::tests::to_option_bool_2d([
            [0, 0, 0, 1, 1, 0],
            [0, 1, 0, 1, 1, 1],
            [1, 1, 0, 1, 1, 1],
            [1, 1, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0],
        ]);
        assert_eq!(ans, (expected_horizontal, expected_vertical));
    }

    #[test]
    fn test_ruleofthree_serializer() {
        let url = "https://pzprxs.vercel.app/p?ruleofthree/6/5/0o100o";
        crate::util::tests::serializer_test(
            problem_for_tests(),
            url,
            serialize_problem,
            deserialize_problem,
        );
    }
}
