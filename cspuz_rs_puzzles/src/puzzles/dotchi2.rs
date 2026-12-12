use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_with_context_pzprxs, url_to_problem, Combinator, Context, ContextBasedGrid,
    MultiDigit, Rooms, Size, Tuple2,
};
use cspuz_rs::solver::Solver;

pub fn solve_dotchi2(
    borders: &graph::InnerGridEdges<Vec<Vec<bool>>>,
    clues: &[Vec<i32>],
) -> Option<graph::BoolGridEdgesIrrefutableFacts> {
    let (h, w) = util::infer_shape(clues);
    if h < 2 || w < 2 {
        return None;
    }

    let mut solver = Solver::new();
    let is_line = &graph::BoolGridEdges::new(&mut solver, (h - 1, w - 1));
    solver.add_answer_key_bool(&is_line.horizontal);
    solver.add_answer_key_bool(&is_line.vertical);

    let is_passed = &graph::single_cycle_grid_edges(&mut solver, is_line);
    solver.add_expr(is_passed.any());

    for room in graph::borders_to_rooms(borders) {
        let pass_black = &solver.bool_var();
        let mut has_white = false;
        let mut has_black = false;
        for (y, x) in room {
            match clues[y][x] {
                0 => continue,
                1 => has_white = true,
                2 => has_black = true,
                _ => return None,
            }

            let is_black = clues[y][x] == 2;
            let passed = is_passed.at((y, x));
            solver.add_expr(passed.iff(pass_black.iff(is_black)));

            let left = is_line.horizontal.at_offset((y, x), (0, -1), false);
            let right = is_line.horizontal.at_offset((y, x), (0, 0), false);
            solver.add_expr(passed.imp((left ^ right).iff(is_black)));
        }
        if has_white && !has_black {
            solver.add_expr(!pass_black);
        }
        if has_black && !has_white {
            solver.add_expr(pass_black);
        }
    }

    solver.irrefutable_facts().map(|f| f.get(is_line))
}

type Problem = (graph::InnerGridEdges<Vec<Vec<bool>>>, Vec<Vec<i32>>);

fn combinator() -> impl Combinator<Problem> {
    Size::new(Tuple2::new(
        Rooms,
        ContextBasedGrid::new(MultiDigit::new(3, 3)),
    ))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let height = problem.0.vertical.len();
    let width = problem.0.vertical[0].len() + 1;
    problem_to_url_with_context_pzprxs(
        combinator(),
        "dotchi2",
        problem.clone(),
        &Context::sized(height, width),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["dotchi2"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rustfmt::skip]
    fn problem_for_tests() -> Problem {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/181070
        (
            graph::InnerGridEdges {
                horizontal: crate::util::tests::to_bool_2d([
                    [0, 0, 0, 0, 0, 0],
                    [1, 1, 1, 1, 1, 1],
                    [0, 0, 0, 0, 0, 0],
                    [1, 1, 1, 1, 1, 1],
                    [0, 0, 0, 0, 0, 0],
                ]),
                vertical: crate::util::tests::to_bool_2d([
                    [0, 0, 1, 0, 0],
                    [0, 0, 1, 0, 0],
                    [0, 0, 0, 0, 0],
                    [0, 0, 0, 0, 0],
                    [0, 0, 1, 0, 0],
                    [0, 0, 1, 0, 0],
                ]),
            },
            vec![
                vec![2, 2, 0, 2, 0, 0],
                vec![0, 2, 0, 1, 0, 0],
                vec![0, 0, 0, 0, 2, 2],
                vec![0, 1, 0, 2, 0, 0],
                vec![1, 2, 0, 0, 1, 1],
                vec![1, 2, 0, 0, 0, 0],
            ]
        )
    }

    #[test]
    fn test_dotchi2_problem() {
        let (borders, clues) = problem_for_tests();
        let ans = solve_dotchi2(&borders, &clues);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        #[rustfmt::skip]
        let expected = graph::BoolGridEdgesIrrefutableFacts {
            horizontal: crate::util::tests::to_option_bool_2d([
                [1, 0, 0, 0, 0],
                [0, 1, 1, 1, 0],
                [1, 1, 0, 0, 1],
                [0, 0, 0, 1, 0],
                [0, 1, 0, 0, 0],
                [0, 1, 1, 0, 1],
            ]),
            vertical: crate::util::tests::to_option_bool_2d([
                [1, 1, 0, 0, 0, 0],
                [1, 0, 0, 0, 1, 0],
                [0, 0, 1, 0, 0, 1],
                [0, 0, 1, 1, 1, 1],
                [0, 1, 0, 1, 1, 1],
            ]),
        };
        assert_eq!(ans, expected);
    }
    #[test]
    fn test_dotchi2_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?dotchi2/6/6/4400440fo3u0oi69083if4f0";
        util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
