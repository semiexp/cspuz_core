use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_with_context_pzprxs, url_to_problem, Choice, Combinator, Context,
    ContextBasedGrid, Dict, HexInt, NumSpaces, Optionalize, Rooms, Size, SizeMapper, Spaces,
    Tuple3,
};
use cspuz_rs::solver::Solver;

pub fn solve_nikuzuke(
    orthogonal_connections: &graph::InnerGridEdges<Vec<Vec<bool>>>,
    dinagonal_connections: &[Vec<Option<i32>>],
    nums: &[Vec<Option<i32>>],
) -> Option<graph::BoolInnerGridEdgesIrrefutableFacts> {
    // diagonal_connections[y][x] indicates the diagonal connection around vertex (y, x):
    // 0: no diagonal connection
    // 1: top-left to bottom-right
    // 2: top-right to bottom-left
    // 3: both
    let (h, w) = util::infer_shape(nums);

    let mut solver = Solver::new();

    let is_border = graph::BoolInnerGridEdges::new(&mut solver, (h, w));
    solver.add_answer_key_bool(&is_border.horizontal);
    solver.add_answer_key_bool(&is_border.vertical);

    let mut clues = vec![];
    for y in 0..h {
        for x in 0..w {
            if let Some(n) = nums[y][x] {
                clues.push((y, x, n));
            }
        }
    }

    let group_id = &solver.int_var_2d((h, w), 0, clues.len() as i32 - 1);
    solver.add_expr(
        group_id
            .slice((.., ..(w - 1)))
            .ne(group_id.slice((.., 1..)))
            .iff(&is_border.vertical),
    );
    solver.add_expr(
        group_id
            .slice((..(h - 1), ..))
            .ne(group_id.slice((1.., ..)))
            .iff(&is_border.horizontal),
    );

    for (i, &(cy, cx, n)) in clues.iter().enumerate() {
        let group = group_id.eq(i as i32);
        solver.add_expr(group.at((cy, cx)));
        if n > 0 {
            solver.add_expr(group.count_true().eq(n));
        }

        let mut g = graph::Graph::new(h * w);
        for y in 0..h {
            for x in 0..w {
                if y < h - 1 && orthogonal_connections.horizontal[y][x] {
                    solver.add_expr(group.at((y, x)).iff(group.at((y + 1, x))));
                }
                if x < w - 1 && orthogonal_connections.vertical[y][x] {
                    solver.add_expr(group.at((y, x)).iff(group.at((y, x + 1))));
                }
                if y < h - 1 {
                    g.add_edge(y * w + x, (y + 1) * w + x);
                }
                if x < w - 1 {
                    g.add_edge(y * w + x, y * w + (x + 1));
                }
            }
        }
        for y in 0..(h - 1) {
            for x in 0..(w - 1) {
                if let Some(d) = dinagonal_connections[y + 1][x + 1] {
                    if (d & 1) != 0 {
                        g.add_edge(y * w + x, (y + 1) * w + (x + 1));
                        solver.add_expr(group.at((y, x)).iff(group.at((y + 1, x + 1))));
                    }
                    if (d & 2) != 0 {
                        g.add_edge((y + 1) * w + x, y * w + (x + 1));
                        solver.add_expr(group.at((y + 1, x)).iff(group.at((y, x + 1))));
                    }
                    if d == 3 {
                        solver.add_expr(!(group.at((y, x)) & group.at((y, x + 1))));
                    }
                }
            }
        }

        graph::active_vertices_connected(&mut solver, group.flatten(), &g);
    }

    solver.irrefutable_facts().map(|f| f.get(&is_border))
}

type Problem = (
    graph::InnerGridEdges<Vec<Vec<bool>>>,
    Vec<Vec<Option<i32>>>,
    Vec<Vec<Option<i32>>>,
);

fn combinator() -> impl Combinator<Problem> {
    Size::new(Tuple3::new(
        Rooms,
        SizeMapper::new(
            ContextBasedGrid::new(Choice::new(vec![
                Box::new(NumSpaces::new(4, 2)),
                Box::new(Spaces::new(None, 'g')),
            ])),
            |h, w| (h + 1, w + 1),
        ),
        ContextBasedGrid::new(Choice::new(vec![
            Box::new(Optionalize::new(HexInt)),
            Box::new(Spaces::new(None, 'g')),
            Box::new(Dict::new(Some(-1), ".")),
        ])),
    ))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let (h, w) = util::infer_shape(&problem.2);
    problem_to_url_with_context_pzprxs(
        combinator(),
        "nikuzuke",
        problem.clone(),
        &Context::sized(h, w),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["nikuzuke"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        let orthogonal_connections = graph::InnerGridEdges {
            horizontal: crate::util::tests::to_bool_2d([
                [0, 0, 0, 0, 0],
                [0, 1, 0, 0, 0],
                [0, 0, 0, 0, 0],
            ]),
            vertical: crate::util::tests::to_bool_2d([
                [0, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
            ]),
        };
        let dinagonal_connections = vec![
            vec![None, None, None, None, None, None],
            vec![None, None, Some(3), None, Some(1), None],
            vec![None, None, None, None, Some(2), None],
            vec![None, None, None, Some(1), None, None],
            vec![None, None, None, None, None, None],
        ];
        let numbers = vec![
            vec![Some(-1), None, None, None, None],
            vec![None, None, None, None, None],
            vec![None, Some(3), None, Some(4), None],
            vec![None, None, Some(5), Some(4), None],
        ];
        (orthogonal_connections, dinagonal_connections, numbers)
    }

    #[test]
    fn test_nikuzuke_problem() {
        let (orthogonal_connections, dinagonal_connections, numbers) = problem_for_tests();
        let ans = solve_nikuzuke(&orthogonal_connections, &dinagonal_connections, &numbers);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = graph::BoolInnerGridEdgesIrrefutableFacts {
            horizontal: crate::util::tests::to_option_bool_2d([
                [1, 1, 1, 1, 0],
                [0, 0, 1, 1, 1],
                [0, 1, 1, 1, 0],
            ]),
            vertical: crate::util::tests::to_option_bool_2d([
                [0, 1, 1, 0],
                [1, 1, 0, 1],
                [1, 1, 1, 1],
                [0, 0, 1, 0],
            ]),
        };
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_nikuzuke_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?nikuzuke/5/4/0000080n8bichbl.p3g4i54g";
        util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
