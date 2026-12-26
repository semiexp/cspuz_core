use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::xsandwich;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let ((clues_up, clues_down, clues_left, clues_right), cells) =
        xsandwich::deserialize_problem(url).ok_or("invalid url")?;
    let ans = xsandwich::solve_xsandwich(&clues_up, &clues_down, &clues_left, &clues_right, &cells);

    let height = clues_left.len();
    let width = clues_up.len();
    let mut board = Board::new(
        BoardKind::Empty,
        height + 2,
        width + 2,
        check_uniqueness(&ans),
    );

    for y in 0..height {
        if let Some(n) = clues_left[y] {
            board.push(Item::cell(y + 1, 0, "black", ItemKind::Num(n)));
        }
        if let Some(n) = clues_right[y] {
            board.push(Item::cell(y + 1, width + 1, "black", ItemKind::Num(n)));
        }
    }
    for x in 0..width {
        if let Some(n) = clues_up[x] {
            board.push(Item::cell(0, x + 1, "black", ItemKind::Num(n)));
        }
        if let Some(n) = clues_down[x] {
            board.push(Item::cell(height + 1, x + 1, "black", ItemKind::Num(n)));
        }
    }

    board.add_grid(1, 1, height, width);

    for y in 0..height {
        for x in 0..width {
            if let Some(n) = cells.as_ref().and_then(|cells| cells[y][x]) {
                if n >= 0 {
                    board.push(Item::cell(y + 1, x + 1, "black", ItemKind::Num(n)));
                } else {
                    board.push(Item::cell(y + 1, x + 1, "black", ItemKind::Text("?")));
                }
            } else if let Some(n) = ans.as_ref().and_then(|ans| ans[y][x]) {
                board.push(Item::cell(y + 1, x + 1, "green", ItemKind::Num(n)));
            }
        }
    }

    Ok(board)
}

#[cfg(test)]
mod tests {
    use super::solve;
    use crate::board::*;
    use crate::compare_board_and_check_no_solution_case;
    use crate::uniqueness::Uniqueness;

    #[test]
    #[rustfmt::skip]
    fn test_solve() {
        compare_board_and_check_no_solution_case!(
            solve("https://opt-pan.github.io/penpa-edit/#m=solve&p=vZRJb9swEIXv+hUFzzxo8SLz5qZ1L6m7uQgCQjBkW4mFyGZKSU1Aw/ntmRkplSgphwZoQWjw/HEbkvOc/ypjnfAQWhByl3vQgpFPn+/O6HPrtkqLLBHv+Lws9kqD4PzLYsFv4ixPHIkzoUWOZD7j9HksejLLJwmC+5FzMt/FyayFjM7c/Gxk2Mgf4gRxKU7MnzJBEz1aBxYMEYwaEPgI3BagEZMGjMadEWOXFm2R0OusGk46czyPhlgk6JGRReAMHp3kmuKCok9xBQflJqD4gaJLcUzxksZ8pHhF8YLiiOKExkzxqhxHBrPqxqlN367hxeBtWK6ydV7qm3ibMEFvyokdy8Mm0UwUuqxJptR9lh7tYentUelksAthsrsdGr9ReoeLtzoe4iyzQFWiFtqmepvZqNCp9TvWWj1Y5BAXewts4gIKOt+n9/ZKybGwEyhiO8X4Lu7sdmjOfHbYI6NPgoUm3IcLPpmZMHNuPkGRtMzBzTco/c/CLLHyJYPyoRqoDYOF8EdeUT+qi9oXLuhlrUFeg6zuZX1Zka9CmhVnuM97mo2SHdRvSJWm0e+tOmzgMJK1rqPqycuduitfbIhFPX893aBJF2WVLqqBdPEU/zjdWXSuHsL9q7+d/2Dcx9prSg/aDfCL42w6aK2a99wFvOcj3LBvJaADbgLaNRSgvqcA9mwF7BVn4apdc2FWXX/hVj2L4VZtl8nIeQY=&a=RZDbCcUwDEN36bc/4vg9S+n+azRXulAoHCz5BNP7fuT7Ll1L9iWHKgruP00MdPQ2gC+krsRmaFDcgeBDwS6McAgRRGIl2SW9DE6JlSyGjakCU9GrYtgQipc1L2t2Ta8HwixCsTm8bOas/P7C8wI="),
            Board {
                kind: BoardKind::Empty,
                height: 8,
                width: 8,
                data: vec![
                    Item { y: 3, x: 1, color: "black", kind: ItemKind::Num(6) },
                    Item { y: 3, x: 15, color: "black", kind: ItemKind::Num(0) },
                    Item { y: 5, x: 1, color: "black", kind: ItemKind::Num(10) },
                    Item { y: 9, x: 15, color: "black", kind: ItemKind::Num(4) },
                    Item { y: 11, x: 1, color: "black", kind: ItemKind::Num(0) },
                    Item { y: 1, x: 3, color: "black", kind: ItemKind::Num(1) },
                    Item { y: 15, x: 3, color: "black", kind: ItemKind::Num(0) },
                    Item { y: 1, x: 5, color: "black", kind: ItemKind::Num(4) },
                    Item { y: 15, x: 7, color: "black", kind: ItemKind::Num(0) },
                    Item { y: 15, x: 9, color: "black", kind: ItemKind::Num(0) },
                    Item { y: 1, x: 13, color: "black", kind: ItemKind::Num(0) },
                    Item { y: 2, x: 3, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 7, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 11, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 13, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 3, color: "black", kind: ItemKind::Wall },
                    Item { y: 4, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 4, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 4, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 4, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 4, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 6, x: 3, color: "black", kind: ItemKind::Wall },
                    Item { y: 6, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 6, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 6, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 6, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 6, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 3, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 3, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 3, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 14, x: 3, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 14, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 14, x: 7, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 14, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 14, x: 11, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 14, x: 13, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 4, color: "black", kind: ItemKind::Wall },
                    Item { y: 3, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 3, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 3, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 3, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 3, x: 14, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 4, color: "black", kind: ItemKind::Wall },
                    Item { y: 5, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 5, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 5, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 5, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 5, x: 14, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 4, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 14, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 4, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 14, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 11, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 11, x: 4, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 14, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 4, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 14, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 3, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 3, x: 5, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 3, x: 7, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 3, x: 9, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 3, x: 11, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 3, x: 13, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 5, x: 3, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 5, x: 5, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 5, x: 7, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 5, x: 9, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 5, x: 11, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 5, x: 13, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 7, x: 3, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 7, x: 5, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 7, x: 7, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 7, x: 9, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 7, x: 11, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 7, x: 13, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 9, x: 3, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 9, x: 5, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 9, x: 7, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 9, x: 9, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 9, x: 11, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 9, x: 13, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 11, x: 3, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 11, x: 5, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 11, x: 7, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 11, x: 9, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 11, x: 11, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 11, x: 13, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 13, x: 3, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 13, x: 5, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 13, x: 7, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 13, x: 9, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 13, x: 11, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 13, x: 13, color: "green", kind: ItemKind::Num(2) },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
