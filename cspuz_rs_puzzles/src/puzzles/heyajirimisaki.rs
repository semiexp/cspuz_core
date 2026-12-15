use cspuz_rs::graph;
use cspuz_rs::items::NumberedArrow;
use cspuz_rs::serializer::{
    problem_to_url_with_context_pzprxs, url_to_problem, Choice, Combinator, Context,
    ContextBasedGrid, Dict, HexInt, NumberedArrowCombinator, Optionalize, Rooms, Size, Spaces,
    Tuple3,
};
use cspuz_rs::solver::{any, Solver};

pub fn solve_heyajirimisaki(
    borders: &graph::InnerGridEdges<Vec<Vec<bool>>>,
    room_clues: &[Vec<Option<i32>>],
    clues: &[Vec<Option<NumberedArrow>>],
) -> Option<(graph::BoolGridEdgesIrrefutableFacts, Vec<Vec<Option<bool>>>)> {
    let (h, w) = borders.base_shape();
    if h < 2 || w < 2 {
        return None;
    }

    let mut solver = Solver::new();
    let is_line = &graph::BoolGridEdges::new(&mut solver, (h - 1, w - 1));
    let is_black = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(&is_line.horizontal);
    solver.add_answer_key_bool(&is_line.vertical);
    solver.add_answer_key_bool(is_black);

    let is_passed = graph::single_cycle_grid_edges(&mut solver, is_line);
    solver.add_expr(is_passed.any());
    solver.add_expr(!is_black.conv2d_and((1, 2)));
    solver.add_expr(!is_black.conv2d_and((2, 1)));

    for room in &graph::borders_to_rooms(borders) {
        for &(y, x) in room {
            if let Some(n) = room_clues[y][x] {
                if n >= 0 {
                    solver.add_expr(is_black.select(room).count_true().eq(n));
                }
            }
        }
    }

    // Each shortest segment crossing two borders must contain a black cell.
    for y in 0..h {
        let mut prev = None;
        for x in 0..w - 1 {
            if borders.vertical[y][x] {
                if let Some(start) = prev {
                    solver.add_expr(is_black.slice_fixed_y((y, start..=x + 1)).any());
                }
                prev = Some(x);
            }
        }
    }
    for x in 0..w {
        let mut prev = None;
        for y in 0..h - 1 {
            if borders.horizontal[y][x] {
                if let Some(start) = prev {
                    solver.add_expr(is_black.slice_fixed_x((start..=y + 1, x)).any());
                }
                prev = Some(y);
            }
        }
    }

    for y in 0..h {
        for x in 0..w {
            let p = (y, x);
            let Some((dir, n)) = clues[y][x] else {
                solver.add_expr(is_passed.at(p) ^ is_black.at(p));
                continue;
            };
            solver.add_expr(!is_passed.at(p));
            solver.add_expr(!is_black.at(p));

            if let Some(cells) = is_black.pointing_cells(p, dir) {
                if n >= 0 {
                    solver.add_expr(cells.count_true().eq(n));
                }
            } else {
                // A circle has exactly one direction with a non-black neighbor.
                solver.add_expr((!is_black.four_neighbors(p)).count_true().eq(1));
                if n < 0 {
                    continue;
                }
                if n < 2 {
                    return None;
                }

                // Check each possible direction directly to keep the expression depth bounded.
                let len = (n - 1) as usize;
                let mut dirs = vec![];
                for cells in [
                    is_black.slice_fixed_x((..y, x)).reverse(),
                    is_black.slice_fixed_x((y + 1.., x)),
                    is_black.slice_fixed_y((y, ..x)).reverse(),
                    is_black.slice_fixed_y((y, x + 1..)),
                ] {
                    if cells.len() < len {
                        continue;
                    }
                    let clear = !cells.slice(..len).any();
                    if cells.len() == len {
                        dirs.push(clear);
                    } else {
                        dirs.push(clear & cells.at(len));
                    }
                }
                solver.add_expr(any(dirs));
            }
        }
    }

    solver
        .irrefutable_facts()
        .map(|f| (f.get(is_line), f.get(is_black)))
}

type Problem = (
    graph::InnerGridEdges<Vec<Vec<bool>>>,
    Vec<Vec<Option<i32>>>,
    Vec<Vec<Option<NumberedArrow>>>,
);

fn combinator() -> impl Combinator<Problem> {
    Size::new(Tuple3::new(
        Rooms,
        ContextBasedGrid::new(Choice::new(vec![
            Box::new(Optionalize::new(HexInt)),
            Box::new(Spaces::new(None, 'g')),
            Box::new(Dict::new(Some(-1), ".")),
        ])),
        ContextBasedGrid::new(Choice::new(vec![
            Box::new(Optionalize::new(NumberedArrowCombinator)),
            Box::new(Spaces::new(None, 'a')),
        ])),
    ))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let (h, w) = problem.0.base_shape();
    problem_to_url_with_context_pzprxs(
        combinator(),
        "heyajirimisaki",
        problem.clone(),
        &Context::sized(h, w),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["heyajirimisaki"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/102095
        let borders = graph::InnerGridEdges {
            horizontal: crate::util::tests::to_bool_2d([
                [0, 0, 0, 0, 0, 0],
                [1, 1, 0, 0, 0, 0],
                [0, 0, 1, 1, 1, 1],
                [1, 1, 0, 0, 0, 0],
                [0, 0, 0, 0, 0, 0],
            ]),
            vertical: crate::util::tests::to_bool_2d([
                [0, 1, 0, 0, 0],
                [0, 1, 0, 0, 0],
                [0, 1, 0, 0, 0],
                [0, 1, 0, 0, 0],
                [0, 1, 0, 0, 0],
                [0, 1, 0, 0, 0],
            ]),
        };
        let room_clues = vec![
            vec![None, None, Some(2), None, None, None],
            vec![None, None, None, None, None, None],
            vec![None, None, None, None, None, None],
            vec![None, None, None, None, None, None],
            vec![None, None, None, None, None, None],
            vec![None, None, None, None, None, None],
        ];
        let mut clues = vec![vec![None; 6]; 6];
        clues[1][0] = Some((cspuz_rs::items::Arrow::Unspecified, 4));
        clues[5][5] = Some((cspuz_rs::items::Arrow::Left, 1));

        (borders, room_clues, clues)
    }

    #[test]
    fn test_heyajirimisaki_problem() {
        let (borders, room_clues, clues) = problem_for_tests();
        let ans = solve_heyajirimisaki(&borders, &room_clues, &clues);
        assert!(ans.is_some());
        let (is_line, is_black) = ans.unwrap();

        let is_line_expected = graph::BoolGridEdgesIrrefutableFacts {
            horizontal: crate::util::tests::to_option_bool_2d([
                [0, 1, 0, 1, 1],
                [0, 0, 1, 0, 0],
                [0, 0, 0, 1, 0],
                [1, 0, 1, 0, 0],
                [0, 0, 1, 0, 1],
                [1, 1, 1, 0, 0],
            ]),
            vertical: crate::util::tests::to_option_bool_2d([
                [0, 1, 1, 1, 0, 1],
                [0, 1, 0, 0, 0, 1],
                [0, 1, 0, 1, 1, 1],
                [1, 0, 1, 0, 1, 1],
                [1, 0, 0, 1, 0, 0],
            ]),
        };

        let is_black_expected = crate::util::tests::to_option_bool_2d([
            [1, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 1, 0],
            [1, 0, 1, 0, 0, 0],
            [0, 0, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [0, 0, 0, 0, 1, 0],
        ]);
        assert_eq!(is_line, is_line_expected);
        assert_eq!(is_black, is_black_expected);
    }

    #[test]
    fn test_heyajirimisaki_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?heyajirimisaki/6/6/8888880c1v00h2zsf04zb31";
        crate::util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
