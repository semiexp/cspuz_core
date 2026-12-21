use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_with_context_pzprxs, url_to_problem, Choice, Choice2, Combinator, Context,
    ContextBasedGrid, Dict, HexInt, Map, MultiDigit, Optionalize, Size, Spaces, Tuple3,
};
use cspuz_rs::solver::{int_constant, Solver};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GravelClue {
    None,
    White,
    Black,
}

pub fn solve_gravel(
    circles: &[Vec<GravelClue>],
    numbers: &[Vec<Option<i32>>],
    holes: &Option<Vec<Vec<bool>>>,
) -> Option<(
    Vec<Vec<Option<bool>>>,
    graph::BoolInnerGridEdgesIrrefutableFacts,
)> {
    let (h, w) = util::infer_shape(circles);
    assert_eq!(util::infer_shape(numbers), (h, w));

    let mut solver = Solver::new();
    let is_black = &solver.bool_var_2d((h, w));
    let is_border = graph::BoolInnerGridEdges::new(&mut solver, (h, w));
    solver.add_answer_key_bool(is_black);
    solver.add_answer_key_bool(&is_border.horizontal);
    solver.add_answer_key_bool(&is_border.vertical);

    // A hole (-1) separates both black (0) and white (positive) runs and acts as a wall.
    let mut ranges = vec![vec![(0, h.min(w) as i32); w]; h];
    if let Some(holes) = holes {
        assert_eq!(util::infer_shape(holes), (h, w));
        for y in 0..h {
            for x in 0..w {
                if holes[y][x] {
                    ranges[y][x] = (-1, -1);
                }
            }
        }
    }
    let side = &solver.int_var_2d_from_ranges((h, w), &ranges);
    solver.add_expr(is_black.iff(side.eq(0)));
    solver.add_expr(
        is_border
            .horizontal
            .iff(side.slice((..(h - 1), ..)).ne(side.slice((1.., ..)))),
    );
    solver.add_expr(
        is_border
            .vertical
            .iff(side.slice((.., ..(w - 1))).ne(side.slice((.., 1..)))),
    );

    // Lengths of runs of equal values ending at each cell, including the cell itself.
    let num_left = &solver.int_var_2d((h, w), 1, w as i32);
    solver.add_expr(num_left.slice_fixed_x((.., 0)).eq(1));
    solver.add_expr(
        num_left.slice((.., 1..)).eq(is_border
            .vertical
            .ite(1, num_left.slice((.., ..(w - 1))) + 1)),
    );
    let num_up = &solver.int_var_2d((h, w), 1, h as i32);
    solver.add_expr(num_up.slice_fixed_y((0, ..)).eq(1));
    solver.add_expr(
        num_up.slice((1.., ..)).eq(is_border
            .horizontal
            .ite(1, num_up.slice((..(h - 1), ..)) + 1)),
    );

    let mut sizes = vec![None; h * w];
    for y in 0..h {
        for x in 0..w {
            if holes.as_ref().is_some_and(|holes| holes[y][x]) {
                continue;
            }
            let p = (y, x);
            let n = numbers[y][x].filter(|&n| n >= 0);
            match circles[y][x] {
                GravelClue::None => {
                    // An uncircled number gives the black area or the white square's side.
                    if let Some(n) = n {
                        solver.add_expr(is_black.at(p) | side.at(p).eq(n));
                        sizes[y * w + x] = Some(is_black.at(p).ite(n, n * n));
                    }
                }
                GravelClue::Black => {
                    solver.add_expr(is_black.at(p));
                    sizes[y * w + x] = n.map(int_constant);
                }
                GravelClue::White => {
                    solver.add_expr(!is_black.at(p));
                    if let Some(n) = n {
                        solver.add_expr(side.at(p).eq(n));
                    }
                }
            }

            // Every horizontal and vertical run of a positive value n has length n.
            // The top row of each such component therefore forces a full n x n square.
            let right = &is_border.vertical.at_offset(p, (0, 0), true);
            let bottom = &is_border.horizontal.at_offset(p, (0, 0), true);
            solver.add_expr((right & !is_black.at(p)).imp(num_left.at(p).eq(side.at(p))));
            solver.add_expr((bottom & !is_black.at(p)).imp(num_up.at(p).eq(side.at(p))));

            // Enumerate both edges by their common bottom-right corner and length.
            // An edge is unsupported exactly when a black run covers its entire length.
            for len in 1..=(y + 1).min(x + 1) as i32 {
                let corner = right & bottom & side.at(p).eq(len);
                if y + 1 < h {
                    let below = (y + 1, x);
                    solver.add_expr(corner.imp(!is_black.at(below) | num_left.at(below).lt(len)));
                }
                if x + 1 < w {
                    let beside = (y, x + 1);
                    solver.add_expr(corner.imp(!is_black.at(beside) | num_up.at(beside).lt(len)));
                }
            }
        }
    }

    if sizes.iter().any(Option::is_some) {
        let (edge_vars, graph) = is_border.clone().dual().representation();
        let edges = (0..graph.n_edges()).map(|i| graph[i]).collect::<Vec<_>>();
        solver.add_graph_division(&sizes, &edges, edge_vars);
    }

    solver
        .irrefutable_facts()
        .map(|f| (f.get(is_black), f.get(&is_border)))
}

type Problem = (
    Vec<Vec<GravelClue>>,
    Vec<Vec<Option<i32>>>,
    Option<Vec<Vec<bool>>>,
);

fn combinator() -> impl Combinator<Problem> {
    Size::new(Tuple3::new(
        ContextBasedGrid::new(Map::new(
            MultiDigit::new(3, 3),
            |c: GravelClue| {
                Some(match c {
                    GravelClue::None => 0,
                    GravelClue::White => 1,
                    GravelClue::Black => 2,
                })
            },
            |n: i32| match n {
                0 => Some(GravelClue::None),
                1 => Some(GravelClue::White),
                2 => Some(GravelClue::Black),
                _ => None,
            },
        )),
        ContextBasedGrid::new(Choice::new(vec![
            Box::new(Optionalize::new(HexInt)),
            Box::new(Spaces::new(None, 'g')),
            Box::new(Dict::new(Some(-1), ".")),
        ])),
        Choice2::new(
            Optionalize::new(ContextBasedGrid::new(Map::new(
                MultiDigit::new(2, 5),
                |x: bool| Some(if x { 1 } else { 0 }),
                |n: i32| Some(n == 1),
            ))),
            Dict::new(None, ""),
        ),
    ))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let (h, w) = util::infer_shape(&problem.0);
    problem_to_url_with_context_pzprxs(
        combinator(),
        "gravel",
        problem.clone(),
        &Context::sized(h, w),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["gravel"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        let mut circles = vec![vec![GravelClue::None; 4]; 5];
        let mut numbers = vec![vec![None; 4]; 5];
        circles[4][0] = GravelClue::White;
        numbers[3][3] = Some(1);
        (circles, numbers, None)
    }

    #[test]
    fn test_gravel_problem() {
        let (circles, numbers, holes) = problem_for_tests();
        let (is_black, borders) = solve_gravel(&circles, &numbers, &holes).unwrap();
        let expected = util::tests::to_option_bool_2d([
            [1, 0, 0, 0],
            [1, 0, 0, 0],
            [1, 0, 0, 0],
            [1, 0, 0, 1],
            [0, 0, 0, 0],
        ]);
        assert_eq!(is_black, expected);
        assert_eq!(
            borders.horizontal,
            util::tests::to_option_bool_2d([
                [0, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 1, 1, 1],
                [1, 0, 0, 1],
            ])
        );
        assert_eq!(
            borders.vertical,
            util::tests::to_option_bool_2d(
                [[1, 0, 0], [1, 0, 0], [1, 0, 0], [1, 0, 1], [1, 0, 1],]
            )
        );
    }

    #[test]
    fn test_gravel_serializer() {
        let url = "https://pzprxs.vercel.app/p?gravel/4/5/0000030u1j";
        util::tests::serializer_test(
            problem_for_tests(),
            url,
            serialize_problem,
            deserialize_problem,
        );
    }
}
