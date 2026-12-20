use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::korokoro;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let (borders, holes) = korokoro::deserialize_problem(url).ok_or("invalid url")?;
    let ans = korokoro::solve_korokoro(&borders, &holes);

    let (h, w) = borders.base_shape();
    let is_valid = |y: usize, x: usize| !holes.as_ref().is_some_and(|holes| holes[y][x]);
    let mut board = Board::new(BoardKind::Empty, h + w, h + w, check_uniqueness(&ans));

    // Rotating clockwise by 45 degrees maps vertex (y, x) to (y + x, h - y + x).
    for y in 0..=h {
        for x in 0..w {
            let above = y > 0 && is_valid(y - 1, x);
            let below = y < h && is_valid(y, x);
            if !above && !below {
                continue;
            }
            let kind = if !above || !below || borders.horizontal[y - 1][x] {
                ItemKind::Backslash
            } else {
                ItemKind::DottedBackslash
            };
            board.push(Item::cell(y + x, h - y + x, "black", kind));
        }
    }
    for y in 0..h {
        for x in 0..=w {
            let left = x > 0 && is_valid(y, x - 1);
            let right = x < w && is_valid(y, x);
            if !left && !right {
                continue;
            }
            let kind = if !left || !right || borders.vertical[y][x - 1] {
                ItemKind::Slash
            } else {
                ItemKind::DottedSlash
            };
            board.push(Item::cell(y + x, h - y + x - 1, "black", kind));
        }
    }

    for y in 0..h {
        for x in 0..w {
            let (color, kind) = if !is_valid(y, x) {
                ("black", ItemKind::Cross)
            } else {
                match ans.as_ref().and_then(|has_ball| has_ball[y][x]) {
                    Some(true) => ("green", ItemKind::FilledCircle),
                    Some(false) => ("green", ItemKind::Dot),
                    None => continue,
                }
            };
            board.push(Item {
                y: (y + x + 1) * 2,
                x: (h - y + x) * 2,
                color,
                kind,
            });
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
            solve("https://pzprxs.vercel.app/p?korokoro/4/4/2ngvdg"),
            Board {
                kind: BoardKind::Empty,
                height: 8,
                width: 8,
                data: vec![
                    Item { y: 1, x: 9, color: "black", kind: ItemKind::Backslash },
                    Item { y: 3, x: 11, color: "black", kind: ItemKind::Backslash },
                    Item { y: 5, x: 13, color: "black", kind: ItemKind::Backslash },
                    Item { y: 7, x: 15, color: "black", kind: ItemKind::Backslash },
                    Item { y: 3, x: 7, color: "black", kind: ItemKind::Backslash },
                    Item { y: 5, x: 9, color: "black", kind: ItemKind::Backslash },
                    Item { y: 7, x: 11, color: "black", kind: ItemKind::Backslash },
                    Item { y: 9, x: 13, color: "black", kind: ItemKind::Backslash },
                    Item { y: 5, x: 5, color: "black", kind: ItemKind::Backslash },
                    Item { y: 7, x: 7, color: "black", kind: ItemKind::DottedBackslash },
                    Item { y: 9, x: 9, color: "black", kind: ItemKind::Backslash },
                    Item { y: 11, x: 11, color: "black", kind: ItemKind::Backslash },
                    Item { y: 7, x: 3, color: "black", kind: ItemKind::DottedBackslash },
                    Item { y: 9, x: 5, color: "black", kind: ItemKind::Backslash },
                    Item { y: 11, x: 7, color: "black", kind: ItemKind::Backslash },
                    Item { y: 13, x: 9, color: "black", kind: ItemKind::DottedBackslash },
                    Item { y: 9, x: 1, color: "black", kind: ItemKind::Backslash },
                    Item { y: 11, x: 3, color: "black", kind: ItemKind::Backslash },
                    Item { y: 13, x: 5, color: "black", kind: ItemKind::Backslash },
                    Item { y: 15, x: 7, color: "black", kind: ItemKind::Backslash },
                    Item { y: 1, x: 7, color: "black", kind: ItemKind::Slash },
                    Item { y: 3, x: 9, color: "black", kind: ItemKind::DottedSlash },
                    Item { y: 5, x: 11, color: "black", kind: ItemKind::DottedSlash },
                    Item { y: 7, x: 13, color: "black", kind: ItemKind::DottedSlash },
                    Item { y: 9, x: 15, color: "black", kind: ItemKind::Slash },
                    Item { y: 3, x: 5, color: "black", kind: ItemKind::Slash },
                    Item { y: 5, x: 7, color: "black", kind: ItemKind::Slash },
                    Item { y: 7, x: 9, color: "black", kind: ItemKind::DottedSlash },
                    Item { y: 9, x: 11, color: "black", kind: ItemKind::Slash },
                    Item { y: 11, x: 13, color: "black", kind: ItemKind::Slash },
                    Item { y: 5, x: 3, color: "black", kind: ItemKind::Slash },
                    Item { y: 7, x: 5, color: "black", kind: ItemKind::DottedSlash },
                    Item { y: 9, x: 7, color: "black", kind: ItemKind::Slash },
                    Item { y: 11, x: 9, color: "black", kind: ItemKind::Slash },
                    Item { y: 13, x: 11, color: "black", kind: ItemKind::Slash },
                    Item { y: 7, x: 1, color: "black", kind: ItemKind::Slash },
                    Item { y: 9, x: 3, color: "black", kind: ItemKind::Slash },
                    Item { y: 11, x: 5, color: "black", kind: ItemKind::Slash },
                    Item { y: 13, x: 7, color: "black", kind: ItemKind::DottedSlash },
                    Item { y: 15, x: 9, color: "black", kind: ItemKind::Slash },
                    Item { y: 2, x: 8, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 4, x: 10, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 6, x: 12, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 8, x: 14, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 4, x: 6, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 6, x: 8, color: "green", kind: ItemKind::Dot },
                    Item { y: 8, x: 10, color: "green", kind: ItemKind::Dot },
                    Item { y: 10, x: 12, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 6, x: 4, color: "green", kind: ItemKind::Dot },
                    Item { y: 8, x: 6, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 10, x: 8, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 12, x: 10, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 8, x: 2, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 10, x: 4, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 12, x: 6, color: "green", kind: ItemKind::Dot },
                    Item { y: 14, x: 8, color: "green", kind: ItemKind::FilledCircle },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
