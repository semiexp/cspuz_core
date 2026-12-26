use crate::util;
use cspuz_rs::graph;
use cspuz_rs::items::{Arrow, NumberedArrow};
use cspuz_rs::serializer::{
    problem_to_url_pzprxs, url_to_problem, Choice2, Combinator, Grid, Map, MaybeSkip,
    NumberedArrowCombinator, Optionalize, Spaces,
};
use cspuz_rs::solver::Solver;

fn is_valid_mask(mask: i32) -> bool {
    matches!(mask, -1 | 1..=7)
}

pub fn solve_lixloop(
    clues: &[Vec<Option<NumberedArrow>>],
) -> Option<(graph::BoolGridEdgesIrrefutableFacts, Vec<Vec<Option<bool>>>)> {
    let (h, w) = util::infer_shape(clues);
    if h < 2 || w < 2 {
        return None;
    }

    let mut solver = Solver::new();
    let is_line = &graph::BoolGridEdges::new(&mut solver, (h - 1, w - 1));
    let is_turn = &solver.bool_var_2d((h, w));
    let is_straight = &solver.bool_var_2d((h, w));
    let is_black = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(&is_line.horizontal);
    solver.add_answer_key_bool(&is_line.vertical);
    solver.add_answer_key_bool(is_black);

    let is_passed = &graph::single_cycle_grid_edges(&mut solver, is_line);
    solver.add_expr(is_passed.any());
    solver.add_expr(is_straight.iff(is_passed & !is_turn));
    solver.add_expr(!is_black.conv2d_and((1, 2)));
    solver.add_expr(!is_black.conv2d_and((2, 1)));

    for y in 0..h {
        for x in 0..w {
            let p = (y, x);
            // A turn has exactly one incident horizontal edge.
            let left = is_line.horizontal.at_offset(p, (0, -1), false);
            let right = is_line.horizontal.at_offset(p, (0, 0), false);
            solver.add_expr(is_turn.at(p).iff(left ^ right));

            if let Some((dir, mask)) = clues[y][x] {
                solver.add_expr(!is_passed.at(p));
                solver.add_expr(!is_black.at(p));
                if !is_valid_mask(mask) {
                    return None;
                }
                if mask == -1 || dir == Arrow::Unspecified {
                    continue;
                }

                let max_count = &solver.int_var(0, (h.max(w) - 1) as i32);
                for (bit, kind) in [(4, is_turn), (2, is_straight), (1, is_black)] {
                    let count = kind.pointing_cells(p, dir).unwrap().count_true();
                    solver.add_expr(if mask & bit != 0 {
                        count.eq(max_count)
                    } else {
                        count.lt(max_count)
                    });
                }
            } else {
                solver.add_expr(is_passed.at(p) ^ is_black.at(p));
            }
        }
    }

    solver
        .irrefutable_facts()
        .map(|f| (f.get(is_line), f.get(is_black)))
}

type Problem = Vec<Vec<Option<NumberedArrow>>>;

fn combinator() -> impl Combinator<Problem> {
    let valid_mask = |clue: NumberedArrow| is_valid_mask(clue.1).then_some(clue);
    let clue = Map::new(NumberedArrowCombinator, valid_mask, valid_mask);
    MaybeSkip::new(
        "b/",
        Grid::new(Choice2::new(Optionalize::new(clue), Spaces::new(None, 'a'))),
    )
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    problem_to_url_pzprxs(combinator(), "lixloop", problem.clone())
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["lixloop"], url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cspuz_rs::items::Arrow;

    fn problem_for_tests() -> Problem {
        let mut problem = vec![vec![None; 6]; 5];
        problem[0][0] = Some((Arrow::Right, 5)); // LX
        problem[2][2] = Some((Arrow::Down, 2)); // I
        problem[2][4] = Some((Arrow::Unspecified, -1)); // ?
        problem[4][5] = Some((Arrow::Left, 2)); // I

        problem
    }

    #[test]
    fn test_lixloop_problem1() {
        let problem = problem_for_tests();
        let ans = solve_lixloop(&problem);
        assert!(ans.is_some());
        let (is_line, is_black) = ans.unwrap();

        let is_line_expected = graph::BoolGridEdgesIrrefutableFacts {
            horizontal: util::tests::to_option_bool_2d([
                [0, 0, 1, 1, 0],
                [1, 0, 1, 0, 1],
                [0, 0, 0, 0, 0],
                [0, 1, 1, 0, 1],
                [1, 1, 1, 1, 0],
            ]),
            vertical: util::tests::to_option_bool_2d([
                [0, 0, 1, 0, 1, 0],
                [1, 1, 0, 1, 0, 1],
                [1, 1, 0, 1, 0, 1],
                [1, 0, 0, 0, 1, 0],
            ]),
        };

        let is_black_expected = util::tests::to_option_bool_2d([
            [0, 1, 0, 0, 0, 1],
            [0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0],
        ]);
        assert_eq!(is_line, is_line_expected);
        assert_eq!(is_black, is_black_expected);
    }

    #[test]
    fn test_yajilin_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?lixloop/6/5/45m22a0.l32";
        util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
