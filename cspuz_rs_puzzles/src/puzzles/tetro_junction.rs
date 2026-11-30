use crate::penpa_editor::{decode_penpa_editor_url, Item, PenpaEditorPuzzle};
use cspuz_rs::graph;
use cspuz_rs::solver::{count_true, Solver};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TetroJunctionArrow {
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

pub fn solve_tetro_junction(
    clues: &[Vec<Option<(TetroJunctionArrow, i32)>>],
) -> Option<graph::BoolInnerGridEdgesIrrefutableFacts> {
    let h = clues.len();
    let w = clues.first()?.len();
    if w == 0 || clues.iter().any(|row| row.len() != w) || h * w % 4 != 0 {
        return None;
    }

    let mut solver = Solver::new();
    let is_border = graph::BoolInnerGridEdges::new(&mut solver, (h, w));
    solver.add_answer_key_bool(&is_border.horizontal);
    solver.add_answer_key_bool(&is_border.vertical);

    // As in Fourcells/Fivecells, every connected region has a fixed size.
    // Graph division also forbids borders inside a region.
    let sizes = &solver.int_var_2d((h, w), 4, 4);
    graph::graph_division_2d(&mut solver, sizes, &is_border);

    let is_junction = &solver.bool_var_2d((h + 1, w + 1));
    for y in 0..=h {
        for x in 0..=w {
            if (y == 0 || y == h) && (x == 0 || x == w) {
                // The corners have exactly two incident frame edges.
                solver.add_expr(!is_junction.at((y, x)));
            } else if y == 0 {
                solver.add_expr(
                    is_junction
                        .at((y, x))
                        .iff(is_border.vertical.at((0, x - 1))),
                );
            } else if y == h {
                solver.add_expr(
                    is_junction
                        .at((y, x))
                        .iff(is_border.vertical.at((h - 1, x - 1))),
                );
            } else if x == 0 {
                solver.add_expr(
                    is_junction
                        .at((y, x))
                        .iff(is_border.horizontal.at((y - 1, 0))),
                );
            } else if x == w {
                solver.add_expr(
                    is_junction
                        .at((y, x))
                        .iff(is_border.horizontal.at((y - 1, w - 1))),
                );
            } else {
                let degree = count_true([
                    is_border.horizontal.at((y - 1, x - 1)),
                    is_border.horizontal.at((y - 1, x)),
                    is_border.vertical.at((y - 1, x - 1)),
                    is_border.vertical.at((y, x - 1)),
                ]);
                solver.add_expr(degree.ne(1));
                solver.add_expr(degree.le(3));
                solver.add_expr(is_junction.at((y, x)).iff(degree.eq(3)));
            }
        }
    }

    for y in 0..h {
        for x in 0..w {
            if let Some((arrow, n)) = clues[y][x] {
                let (dy, dx) = match arrow {
                    TetroJunctionArrow::UpLeft => (-1, -1),
                    TetroJunctionArrow::UpRight => (-1, 1),
                    TetroJunctionArrow::DownLeft => (1, -1),
                    TetroJunctionArrow::DownRight => (1, 1),
                };
                // Start at the corner of the clue cell in the arrow's direction,
                // then follow the diagonal, including its endpoint on the frame.
                let mut yy = y as i32 + if dy > 0 { 1 } else { 0 };
                let mut xx = x as i32 + if dx > 0 { 1 } else { 0 };
                let mut junctions = vec![];
                while 0 <= yy && yy <= h as i32 && 0 <= xx && xx <= w as i32 {
                    junctions.push(is_junction.at((yy as usize, xx as usize)));
                    yy += dy;
                    xx += dx;
                }
                solver.add_expr(count_true(junctions).eq(n));
            }
        }
    }

    solver.irrefutable_facts().map(|f| f.get(&is_border))
}

type Problem = Vec<Vec<Option<(TetroJunctionArrow, i32)>>>;

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    let decoded = match decode_penpa_editor_url(url).ok()? {
        PenpaEditorPuzzle::Square(s) => s,
        _ => return None,
    };

    let mut ret = vec![vec![None; decoded.width()]; decoded.height()];
    for y in 0..decoded.height() {
        for x in 0..decoded.width() {
            let mut number = None;
            let mut arrow = None;
            for item in decoded.get_cell(y, x) {
                match item {
                    Item::Text(text) => {
                        let n = text.text.parse::<i32>().ok()?;
                        if n < 0 || number.replace(n).is_some() {
                            return None;
                        }
                    }
                    Item::Symbol(symbol) if symbol.name == "arrow_B_G" => {
                        // Penpa stores the arrow direction in the first symbol field.
                        let direction = match symbol.color_id {
                            2 => TetroJunctionArrow::UpLeft,
                            4 => TetroJunctionArrow::UpRight,
                            6 => TetroJunctionArrow::DownRight,
                            8 => TetroJunctionArrow::DownLeft,
                            _ => return None,
                        };
                        if arrow.replace(direction).is_some() {
                            return None;
                        }
                    }
                    _ => (),
                }
            }
            ret[y][x] = match (arrow, number) {
                (Some(arrow), Some(n)) => Some((arrow, n)),
                (None, None) => None,
                _ => return None,
            };
        }
    }
    Some(ret)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        let mut ret = vec![vec![None; 5]; 4];
        ret[0][1] = Some((TetroJunctionArrow::UpLeft, 1));
        ret[1][3] = Some((TetroJunctionArrow::DownRight, 2));
        ret[2][0] = Some((TetroJunctionArrow::DownLeft, 1));
        ret[2][1] = Some((TetroJunctionArrow::DownRight, 0));
        ret
    }

    #[test]
    fn test_tetro_junction_problem() {
        let problem = problem_for_tests();
        let ans = solve_tetro_junction(&problem);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = graph::BoolInnerGridEdgesIrrefutableFacts {
            horizontal: crate::util::tests::to_option_bool_2d([
                [0, 1, 0, 1, 0],
                [0, 1, 1, 1, 0],
                [1, 0, 1, 0, 1],
            ]),
            vertical: crate::util::tests::to_option_bool_2d([
                [1, 0, 1, 0],
                [0, 1, 0, 1],
                [1, 0, 1, 1],
                [0, 1, 0, 0],
            ]),
        };

        assert_eq!(ans, expected);
    }

    #[test]
    fn test_tetro_junction_serializer() {
        let url = "https://opt-pan.github.io/penpa-edit/#m=edit&p=7VZBT/NGEL3nV1R7nsN6bUPsG1DgwgdtoULIiiInGIhwYurY5ZOj/HdmZtdNHHsNKYheqsirlzezs7Nj7+xb/lXGeQI+eOAOQYKDP6WG4ASID31+pPndzIo0CX+Bo7J4ynIEAFdnZ/AQp8tkEBmv0WBVBWF1BNV5GAklgB9HjKD6PVxVP8LqEqprNAlwkLtA5AhQCE838JbthE406UjElwYjvEMY53n2Oj4en2vqtzCqbkDQQsc8naCYZ38nQs/j/9NsPpkRMYkL3M3yafZiLMvyPnsuja8zWkN1xPmaKR1Ju5ukCeqkCXUkTXv5fNLJ/WOyLCddGQej9RpL/wfmPA4jSv/PDRxu4HW4wvEyXAnl1JvV70e4igh8Xf8Qw12PgAhZExjI4XB3dTgFOzvUQQ/aNIUetmlaYNcbFzjjZRSPN7gRqFwef+VR8ujzeME+pzze8njCo8fjAfscUin2Ktb2TvdNRygJCvflSRC+BB/rRFDhiXMNdEF5GroOUMUIeofgYZUYBuBL4xAYVu9SDF0IcIKLL8RxwXEwDuIAT67U0JFIGxx4EPiGDdAZY/JEPPXKYIm45glLHTygIAYqCDBxdlDI1phWrzOhIAZLD7H2GfoQUCLvvpoIS0adiH64EzsaDSJsOGKZpeNlmT/EUzw33I/wdCC3KOeTJBdhkZeGSbPsJZ0tmm6zx0WWJ50mIunUdfhPsvyegm8ZXuM0bRC6vTao6Syfpk2qyPF0b/3nr7/BzOPiqUFsta9GpGRRNBMo4maK8XO8s9p8s+f1QPwU/OBJVgegsMD/t/P/rJ3Ti5Df1qe+pm1G1TV+NlBdgXgpx/F4mqUCVQHY+VNsDNzEbEbsN1iRbmPg9MzsNfaG1Z3KFpYboM2IW7HP5P775TM/ke2/K98FtgG+1Cwz66vIMlffgrZV9dVli2xuM1tWfKnajHzN7l1gnKlv5S7jHcnmD/LvhPuQmUugr25Lrlo22IwsJKxvTesAWxFYeVjfi9YNfWbUD/ZPv8/a9wXXGqTve0Ep0rflHrMRL/udu2/vyHyNZ3mnBEK6VkFNtlPuGL6leJBvaRtasC1vkO1QOMjuihyk2joHyZbUQc6idijqruChrHY1Dy3Vkj201LbyiUaDNw==";
        let problem = deserialize_problem(url).unwrap();
        assert_eq!(problem, problem_for_tests());
    }
}
