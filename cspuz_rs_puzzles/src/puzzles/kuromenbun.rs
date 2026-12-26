use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_with_context_pzprxs, url_to_problem, Choice, Combinator, Context,
    ContextBasedGrid, Dict, HexInt, Optionalize, Rooms, Size, Spaces, Tuple2,
};
use cspuz_rs::solver::{count_true, Solver};

pub fn solve_kuromenbun(
    borders: &graph::InnerGridEdges<Vec<Vec<bool>>>,
    clues: &[Vec<Option<i32>>],
) -> Option<Vec<Vec<Option<bool>>>> {
    let (h, w) = util::infer_shape(clues);

    let mut solver = Solver::new();
    let is_black = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(is_black);

    for y in 0..h {
        for x in 0..w {
            if let Some(n) = clues[y][x] {
                solver.add_expr(!is_black.at((y, x)));

                let is_reachable = &solver.bool_var_2d((h, w));
                solver.add_expr(is_reachable.at((y, x)));
                solver.add_expr(is_reachable.imp(!is_black));

                let mut g = graph::Graph::new(h * w);
                for y2 in 0..h {
                    for x2 in 0..w {
                        if (y2, x2) != (y, x) && clues[y2][x2].is_some() {
                            solver.add_expr(!is_reachable.at((y2, x2)));
                        }
                        if y2 < h - 1 && !borders.horizontal[y2][x2] {
                            g.add_edge(y2 * w + x2, (y2 + 1) * w + x2);
                            solver.add_expr(
                                (!is_black.at((y2, x2)) & !is_black.at((y2 + 1, x2))).imp(
                                    is_reachable.at((y2, x2)).iff(is_reachable.at((y2 + 1, x2))),
                                ),
                            );
                        }
                        if x2 < w - 1 && !borders.vertical[y2][x2] {
                            g.add_edge(y2 * w + x2, y2 * w + x2 + 1);
                            solver.add_expr(
                                (!is_black.at((y2, x2)) & !is_black.at((y2, x2 + 1))).imp(
                                    is_reachable.at((y2, x2)).iff(is_reachable.at((y2, x2 + 1))),
                                ),
                            );
                        }
                    }
                }
                graph::active_vertices_connected(&mut solver, is_reachable.flatten(), &g);

                let mut adj = vec![];
                for y2 in 0..h {
                    for x2 in 0..w {
                        adj.push(
                            is_black.at((y2, x2)) & is_reachable.four_neighbors((y2, x2)).any(),
                        );
                    }
                }

                if n >= 0 {
                    solver.add_expr(count_true(adj).eq(n));
                }
            }
        }
    }

    solver.irrefutable_facts().map(|f| f.get(is_black))
}

type Problem = (graph::InnerGridEdges<Vec<Vec<bool>>>, Vec<Vec<Option<i32>>>);

fn combinator() -> impl Combinator<Problem> {
    Size::new(Tuple2::new(
        Rooms,
        ContextBasedGrid::new(Choice::new(vec![
            Box::new(Optionalize::new(HexInt)),
            Box::new(Spaces::new(None, 'g')),
            Box::new(Dict::new(Some(-1), ".")),
        ])),
    ))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let height = problem.0.vertical.len();
    let width = problem.0.vertical[0].len() + 1;
    problem_to_url_with_context_pzprxs(
        combinator(),
        "kuromenbun",
        problem.clone(),
        &Context::sized(height, width),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["kuromenbun"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        let borders = graph::InnerGridEdges {
            horizontal: crate::util::tests::to_bool_2d([
                [1, 0, 1, 0, 0],
                [0, 1, 0, 1, 0],
                [1, 0, 1, 1, 0],
            ]),
            vertical: crate::util::tests::to_bool_2d([
                [0, 1, 0, 0],
                [1, 1, 1, 0],
                [1, 1, 0, 1],
                [0, 0, 1, 1],
            ]),
        };
        let clues = vec![
            vec![None, Some(4), None, Some(3), None],
            vec![Some(-1), None, None, None, Some(3)],
            vec![None, None, Some(4), None, None],
            vec![None, Some(1), None, Some(0), None],
        ];
        (borders, clues)
    }

    #[test]
    fn test_kuromenbun_problem() {
        let (borders, clues) = problem_for_tests();
        let ans = solve_kuromenbun(&borders, &clues);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = crate::util::tests::to_option_bool_2d([
            [1, 0, 1, 0, 1],
            [0, 0, 1, 1, 0],
            [0, 1, 0, 0, 1],
            [0, 0, 0, 0, 0],
        ]);
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_kuromenbun_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?kuromenbun/5/4/9r9gkamg4g3g.i3h4i1g0g";
        crate::util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
