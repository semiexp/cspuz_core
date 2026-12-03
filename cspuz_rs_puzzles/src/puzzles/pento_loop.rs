use crate::penpa_editor::{decode_penpa_editor_url, Item, PenpaEditorPuzzle};
use crate::util;
use cspuz_rs::graph;
use cspuz_rs::polyomino::{pentominoes, pentominoes_ids, polyomino_placement};
use cspuz_rs::solver::Solver;

pub fn solve_pento_loop(
    clues: &[Vec<Option<i32>>],
) -> Option<(graph::BoolGridEdgesIrrefutableFacts, Vec<Vec<Option<bool>>>)> {
    let (h, w) = util::infer_shape(clues);

    let mut solver = Solver::new();
    let is_line = &graph::BoolGridEdges::new(&mut solver, (h - 1, w - 1));
    solver.add_answer_key_bool(&is_line.horizontal);
    solver.add_answer_key_bool(&is_line.vertical);

    let is_passed = &graph::single_cycle_grid_edges(&mut solver, is_line);
    let is_black = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(is_black);
    solver.add_expr(is_passed ^ is_black);

    let mut given_piece_ids = vec![vec![None; w]; h];
    for y in 0..h {
        for x in 0..w {
            if let Some(id) = clues[y][x] {
                solver.add_expr(is_black.at((y, x)));
                if id >= 0 {
                    given_piece_ids[y][x] = Some(id as usize);
                }
            }
        }
    }
    polyomino_placement(
        &mut solver,
        is_black,
        &pentominoes(),
        Some(&given_piece_ids),
        &[],
        &[],
        false,
    );

    solver
        .irrefutable_facts()
        .map(|f| (f.get(is_line), f.get(is_black)))
}

type Problem = Vec<Vec<Option<i32>>>;

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    let decoded = match decode_penpa_editor_url(url).ok()? {
        PenpaEditorPuzzle::Square(s) => s,
        _ => return None,
    };

    let piece_ids = pentominoes_ids();
    let mut ret = vec![vec![None; decoded.width()]; decoded.height()];
    for y in 0..decoded.height() {
        for x in 0..decoded.width() {
            for item in decoded.get_cell(y, x) {
                if let Item::Text(text) = item {
                    let mut chars = text.text.chars();
                    let c = chars.next()?;
                    if chars.next().is_some() {
                        return None;
                    }
                    let id = if c == '?' {
                        -1
                    } else {
                        piece_ids.iter().position(|&id| id == c)? as i32
                    };
                    if ret[y][x].replace(id).is_some() {
                        return None;
                    }
                }
            }
        }
    }
    Some(ret)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/180651
        let mut ret = vec![vec![None; 8]; 8];
        ret[1][5] = Some(4); // P
        ret[2][4] = Some(4); // P
        ret[5][4] = Some(8); // W
        ret[6][3] = Some(7); // V
        ret
    }

    #[test]
    fn test_pento_loop_problem() {
        let problem = problem_for_tests();
        let ans = solve_pento_loop(&problem);
        assert!(ans.is_some());
        let (is_line, is_black) = ans.unwrap();

        let is_line_expected = graph::BoolGridEdgesIrrefutableFacts {
            horizontal: util::tests::to_option_bool_2d([
                [0, 0, 1, 0, 0, 0, 1],
                [0, 0, 0, 0, 0, 0, 0],
                [0, 1, 0, 0, 0, 1, 0],
                [1, 0, 1, 0, 1, 0, 0],
                [0, 0, 0, 1, 0, 0, 0],
                [0, 0, 1, 0, 0, 0, 1],
                [0, 0, 0, 0, 1, 0, 1],
                [1, 1, 1, 1, 0, 1, 1],
            ]),
            vertical: util::tests::to_option_bool_2d([
                [0, 0, 1, 1, 0, 0, 1, 1],
                [0, 0, 1, 1, 0, 0, 1, 1],
                [0, 1, 0, 1, 0, 1, 0, 1],
                [1, 0, 1, 0, 1, 0, 0, 1],
                [1, 0, 1, 1, 0, 0, 0, 1],
                [1, 0, 0, 0, 0, 0, 1, 0],
                [1, 0, 0, 0, 1, 1, 0, 1],
            ]),
        };

        let is_black_expected = util::tests::to_option_bool_2d([
            [1, 1, 0, 0, 1, 1, 0, 0],
            [1, 1, 0, 0, 1, 1, 0, 0],
            [1, 0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 1, 0],
            [0, 1, 0, 0, 0, 1, 1, 0],
            [0, 1, 0, 0, 1, 1, 0, 0],
            [0, 1, 1, 1, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0],
        ]);

        assert_eq!(is_line, is_line_expected);
        assert_eq!(is_black, is_black_expected);
    }

    #[test]
    fn test_pento_loop_serializer() {
        let url = "https://opt-pan.github.io/penpa-edit/#m=solve&p=vZTfb5swEMff+Sume/YDkB9L/JZ1zV66rNuyRZWFIiehDSuJOwNr5yj923s+MxFD9jBNqiyfjg+H/cXcl+JnJXXKRjh6IxayCEevH9OMwzHNsB7zrMxT/oZNqnKrNCaMfZpO2a3MizQQdVUSCIiAQYwzguQZ1mq3yuBZwG/5I8uzPXJIgoP5wg9myUVyZOZbk46a9Cs/YJzxA/R7wAVcA2qzazIY9FtgHFqwaEAURpZ8/0NwpYjWu6E4pRhTnON2zPQovqcYUhxQvKKaS4oLihcU+xSHVPPWCg4CEQ/p/JoxeN1rPHs8WShUviwqfSvXKfBSVykjtK92q1QDp+/lUK7UA34Sryy72yudNnda5enmzoeufqX0prX4o8xzD7he89A60+vcR6XOvGuptXr0yE6WWw+sZImdWWyzB3+ldF/6AkrpS5T3srXbrnnnYwBPQFOgF4YsxvM9mDE3E2Y+YG+ddDkzn7FvP3Izs20rALuOWoeKYkwvm3RB92124WAUYj6rc0xvMHXnsrxy5JoLM7e2YeYdPW1T2KlfKNXpsNfOaAhOjsPdKaqNuq/q2sh6YUJy60fOaO41mm3qNNvsjGb7Kv+t+fTn0BI8To7uU4T/9Nd4Bcc/1WZTuvHbSS8hPuM5pGfNVfOOv5B3nGQ37JoJ6Rk/IW1bClHXVQg7xkL2F2/ZVdv2sqraDrNbdUxmtzr1mUiCFw==&a=RZFRDgQhCEPvMt98iArKWTZ7/2tsO9VsMqkvUIoTP5/HW3sM6tCelAUZLA7WxqYUZHbKgAS7MSHJ7goKLZuNzYAiFQOqnq9xTzdvw1h62edh1DwOo9Yu4/Ql9gb2wzgd8y8z52TyvJnM8zyM8+T0bb0uTWSSyqaSR7ehLNBUEgpT94E9tBX2kA+m0BaYQjsCXflAKR/sqZSATxOgPBPLUrfKfidASzfIeWdBS7OZdxa0tqhs6z8wuOWDfau71vWBtrbBXtoGe6kL++kWn0tXAB4jXXwLvuj/+/4A";
        let problem = deserialize_problem(url).unwrap();
        assert_eq!(problem, problem_for_tests());
    }
}
