use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_with_context_pzprxs, url_to_problem, Choice2, Combinator, Context,
    ContextBasedGrid, Dict, Map, MultiDigit, Optionalize, Rooms, Size, Tuple2,
};
use cspuz_rs::solver::Solver;

pub fn solve_korokoro(
    borders: &graph::InnerGridEdges<Vec<Vec<bool>>>,
    holes: &Option<Vec<Vec<bool>>>,
) -> Option<Vec<Vec<Option<bool>>>> {
    let (h, w) = borders.base_shape();

    let mut solver = Solver::new();
    let has_ball = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(has_ball);

    // The boundary of a hole acts as an outer wall, even if it is not encoded in Rooms.
    let mut borders = borders.clone();
    if let Some(holes) = holes {
        for y in 0..h {
            for x in 0..w {
                if x + 1 < w && holes[y][x] != holes[y][x + 1] {
                    borders.vertical[y][x] = true;
                }
                if y + 1 < h && holes[y][x] != holes[y + 1][x] {
                    borders.horizontal[y][x] = true;
                }
            }
        }
    }

    let partition = graph::borders_to_room_partition(&borders);
    let room_id = &partition.room_id;
    let mut num_balls = vec![];
    for room in &partition.rooms {
        let (y, x) = room[0];
        if holes.as_ref().is_some_and(|holes| holes[y][x]) {
            solver.add_expr(!has_ball.select(room));
            num_balls.push(None);
            continue;
        }
        let n = solver.int_var(1, room.len() as i32);
        solver.add_expr(has_ball.select(room).count_true().eq(&n));
        num_balls.push(Some(n));
    }

    // Both downhill directions need support from a wall or another ball.
    for y in 0..h {
        for x in 0..w {
            let a = room_id[y][x];
            let Some(na) = &num_balls[a] else {
                continue;
            };
            let mut check_edge = |ny: usize, nx: usize, wall: bool| {
                let b = room_id[ny][nx];
                if !wall {
                    solver.add_expr(has_ball.at((y, x)).imp(has_ball.at((ny, nx))));
                } else if a != b {
                    if let Some(nb) = &num_balls[b] {
                        solver.add_expr(na.ne(nb));
                    }
                }
            };
            if x + 1 < w {
                check_edge(y, x + 1, borders.vertical[y][x]);
            }
            if y + 1 < h {
                check_edge(y + 1, x, borders.horizontal[y][x]);
            }
        }
    }

    graph::active_vertices_connected_2d(&mut solver, has_ball);
    solver.add_expr(!has_ball.conv2d_and((2, 2)));

    solver.irrefutable_facts().map(|f| f.get(has_ball))
}

type Problem = (
    graph::InnerGridEdges<Vec<Vec<bool>>>,
    Option<Vec<Vec<bool>>>,
);

fn combinator() -> impl Combinator<Problem> {
    Size::new(Tuple2::new(
        Rooms,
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
    let (h, w) = problem.0.base_shape();
    problem_to_url_with_context_pzprxs(
        combinator(),
        "korokoro",
        problem.clone(),
        &Context::sized(h, w),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["korokoro"], url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util;

    fn problem_for_tests() -> Problem {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/180789
        let borders = graph::InnerGridEdges {
            horizontal: util::tests::to_bool_2d([[1, 1, 1, 1], [1, 0, 1, 1], [0, 1, 1, 0]]),
            vertical: util::tests::to_bool_2d([[0, 0, 0], [1, 0, 1], [0, 1, 1], [1, 1, 0]]),
        };
        (borders, None)
    }

    #[test]
    fn test_korokoro_problem() {
        let (borders, holes) = problem_for_tests();
        let ans = solve_korokoro(&borders, &holes).unwrap();
        let expected = util::tests::to_option_bool_2d([
            [1, 1, 1, 1],
            [1, 0, 0, 1],
            [0, 1, 1, 1],
            [1, 1, 0, 1],
        ]);
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_korokoro_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?korokoro/4/4/2ngvdg";
        util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
