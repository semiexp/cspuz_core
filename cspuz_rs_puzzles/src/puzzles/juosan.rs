use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_with_context, url_to_problem, Choice, Combinator, Context, Dict, HexInt,
    Optionalize, RoomsWithValues, Size, Spaces,
};
use cspuz_rs::solver::{count_true, Solver};

pub fn solve_juosan(
    borders: &graph::InnerGridEdges<Vec<Vec<bool>>>,
    clues: &[Option<i32>],
) -> Option<Vec<Vec<Option<bool>>>> {
    let (h, w) = borders.base_shape();

    let mut solver = Solver::new();
    let is_vertical = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(is_vertical);

    if w >= 3 {
        solver.add_expr(!is_vertical.conv2d_and((1, 3)));
    }
    if h >= 3 {
        solver.add_expr(is_vertical.conv2d_or((3, 1)));
    }

    let rooms = graph::borders_to_rooms(borders);
    assert_eq!(rooms.len(), clues.len());

    for i in 0..rooms.len() {
        if let Some(n) = clues[i] {
            if n < 0 {
                continue;
            }
            let room_size = rooms[i].len() as i32;
            if n < (room_size as i32 + 1) / 2 {
                return None;
            }
            let num_vertical = count_true(is_vertical.select(&rooms[i]));
            solver.add_expr(num_vertical.eq(n) | num_vertical.eq(room_size - n));
        }
    }

    solver.irrefutable_facts().map(|f| f.get(is_vertical))
}

type Problem = (graph::InnerGridEdges<Vec<Vec<bool>>>, Vec<Option<i32>>);

fn combinator() -> impl Combinator<Problem> {
    Size::new(RoomsWithValues::new(Choice::new(vec![
        Box::new(Optionalize::new(HexInt)),
        Box::new(Spaces::new(None, 'g')),
        Box::new(Dict::new(Some(-1), ".")),
    ])))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let height = problem.0.vertical.len();
    let width = problem.0.vertical[0].len() + 1;
    problem_to_url_with_context(
        combinator(),
        "juosan",
        problem.clone(),
        &Context::sized(height, width),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["juosan"], url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util;

    fn problem_for_tests() -> Problem {
        let borders = graph::InnerGridEdges {
            horizontal: util::tests::to_bool_2d([
                [0, 1, 1, 0, 1],
                [0, 1, 1, 0, 0],
                [1, 0, 0, 1, 1],
            ]),
            vertical: util::tests::to_bool_2d([
                [1, 0, 1, 1],
                [1, 0, 0, 1],
                [1, 1, 1, 1],
                [0, 1, 0, 1],
            ]),
        };
        let clues = vec![
            Some(3),
            Some(2),
            Some(4),
            None,
            Some(2),
            Some(3),
            Some(3),
            None,
        ];
        (borders, clues)
    }

    #[test]
    fn test_juosan_problem() {
        let (borders, clues) = problem_for_tests();
        let expected = util::tests::to_option_bool_2d([
            [1, 0, 0, 1, 1],
            [1, 0, 1, 1, 0],
            [1, 1, 0, 1, 0],
            [1, 1, 0, 0, 1],
        ]);
        assert_eq!(solve_juosan(&borders, &clues), Some(expected));
    }

    #[test]
    fn test_juosan_serializer() {
        let problem = problem_for_tests();
        let url = "https://puzz.link/p?juosan/5/4/n7qgdcj324g233g";
        util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
