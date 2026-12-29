use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url, url_to_problem, Choice, Combinator, Dict, Grid, HexInt, Optionalize, Spaces,
};
use cspuz_rs::solver::{any, Solver};

pub fn solve_mochikoro(clues: &[Vec<Option<i32>>]) -> Option<Vec<Vec<Option<bool>>>> {
    let (h, w) = util::infer_shape(clues);

    let mut solver = Solver::new();
    let is_black = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(is_black);

    let is_white = &!is_black;
    let g = graph::grid_graph((h, w), graph::GridNeighborhood::Eight);
    graph::active_vertices_connected(&mut solver, is_white.flatten(), &g);
    solver.add_expr(is_black.any());

    // Forbidding three white cells in a 2x2 square makes every white component rectangular.
    for y in 0..(h - 1) {
        for x in 0..(w - 1) {
            let n_black = is_black.slice((y..(y + 2), x..(x + 2))).count_true();
            solver.add_expr(n_black.ne(1) & n_black.ne(4));
        }
    }

    let mut prev_clues = vec![];
    for y in 0..h {
        for x in 0..w {
            let Some(n) = clues[y][x] else {
                continue;
            };
            solver.add_expr(is_white.at((y, x)));

            // Two clues in the same rectangle would have an all-white bounding box.
            for &(y2, x2, n2) in &prev_clues {
                let area = (y - y2 + 1) * (x.abs_diff(x2) + 1);
                if (n >= 0 && area > n as usize) || (n2 >= 0 && area > n2 as usize) {
                    continue;
                }
                solver.add_expr(is_black.slice((y2..=y, x.min(x2)..=x.max(x2))).any());
            }
            prev_clues.push((y, x, n));

            if n < 0 {
                continue;
            }
            let up = is_white.slice_fixed_x((..y, x)).reverse();
            let down = is_white.slice_fixed_x(((y + 1).., x));
            let left = is_white.slice_fixed_y((y, ..x)).reverse();
            let right = is_white.slice_fixed_y((y, (x + 1)..));
            let height = up.consecutive_prefix_true() + down.consecutive_prefix_true() + 1;
            let width = left.consecutive_prefix_true() + right.consecutive_prefix_true() + 1;

            // The two runs through the clue give the sides of its rectangle.
            let mut cand = vec![];
            for a in 1..=h as i32 {
                if n % a == 0 && n / a <= w as i32 {
                    cand.push(height.eq(a) & width.eq(n / a));
                }
            }
            solver.add_expr(any(cand));
        }
    }

    solver.irrefutable_facts().map(|f| f.get(is_black))
}

type Problem = Vec<Vec<Option<i32>>>;

fn combinator() -> impl Combinator<Problem> {
    Grid::new(Choice::new(vec![
        Box::new(Optionalize::new(HexInt)),
        Box::new(Spaces::new(None, 'g')),
        Box::new(Dict::new(Some(-1), ".")),
    ]))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    problem_to_url(combinator(), "mochikoro", problem.clone())
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["mochikoro"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        // puzsq example problem by ゆずっこ (CC0) https://puzsq.logicpuzzle.app/puzzle/102322
        vec![
            vec![Some(2), None, Some(1), None, None, Some(1)],
            vec![None, None, None, None, None, None],
            vec![None, None, None, None, None, None],
            vec![None, None, None, None, None, None],
            vec![None, None, None, None, None, None],
            vec![Some(2), None, None, Some(2), None, Some(1)],
        ]
    }

    #[test]
    fn test_mochikoro_problem() {
        let ans = solve_mochikoro(&problem_for_tests()).unwrap();
        let expected = util::tests::to_option_bool_2d([
            [0, 1, 0, 1, 1, 0],
            [0, 1, 1, 0, 0, 1],
            [1, 0, 0, 1, 1, 0],
            [1, 0, 0, 1, 0, 1],
            [0, 1, 1, 1, 0, 1],
            [0, 1, 0, 0, 1, 0],
        ]);
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_mochikoro_multiple_answers() {
        let clues = vec![vec![Some(1), None], vec![None, None]];
        assert_eq!(
            solve_mochikoro(&clues),
            Some(util::tests::to_option_bool_2d([[0, 1], [1, -1]]))
        );
    }

    #[test]
    fn test_mochikoro_no_answer() {
        assert!(solve_mochikoro(&[vec![Some(2), None]]).is_none());
        assert!(solve_mochikoro(&[vec![Some(1), None, Some(1)]]).is_none());
        assert!(solve_mochikoro(&[vec![Some(2), Some(-1), None]]).is_none());
    }

    #[test]
    fn test_mochikoro_serializer() {
        let url = "https://puzz.link/p?mochikoro/6/6/2g1h1zj2h2g1";
        util::tests::serializer_test(
            problem_for_tests(),
            url,
            serialize_problem,
            deserialize_problem,
        );
    }
}
