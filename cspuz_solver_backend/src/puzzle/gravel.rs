use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::gravel::{self, GravelClue};

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let (circles, numbers, holes) = gravel::deserialize_problem(url).ok_or("invalid url")?;
    let ans = gravel::solve_gravel(&circles, &numbers, &holes);

    let h = circles.len();
    let w = circles[0].len();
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
            let (color, kind) = if !above || !below {
                ("black", ItemKind::Backslash)
            } else {
                match ans.as_ref().and_then(|(_, b)| b.horizontal[y - 1][x]) {
                    Some(true) => ("green", ItemKind::Backslash),
                    Some(false) => continue,
                    None => ("black", ItemKind::DottedBackslash),
                }
            };
            board.push(Item::cell(y + x, h - y + x, color, kind));
        }
    }
    for y in 0..h {
        for x in 0..=w {
            let left = x > 0 && is_valid(y, x - 1);
            let right = x < w && is_valid(y, x);
            if !left && !right {
                continue;
            }
            let (color, kind) = if !left || !right {
                ("black", ItemKind::Slash)
            } else {
                match ans.as_ref().and_then(|(_, b)| b.vertical[y][x - 1]) {
                    Some(true) => ("green", ItemKind::Slash),
                    Some(false) => continue,
                    None => ("black", ItemKind::DottedSlash),
                }
            };
            board.push(Item::cell(y + x, h - y + x - 1, color, kind));
        }
    }

    for y in 0..h {
        for x in 0..w {
            let vertex = |color, kind| Item {
                y: (y + x + 1) * 2,
                x: (h - y + x) * 2,
                color,
                kind,
            };
            if !is_valid(y, x) {
                board.push(vertex("black", ItemKind::Cross));
                continue;
            }
            let (color, black) = match circles[y][x] {
                GravelClue::Black => ("black", Some(true)),
                GravelClue::White => ("black", Some(false)),
                GravelClue::None => (
                    "green",
                    ans.as_ref().and_then(|(is_black, _)| is_black[y][x]),
                ),
            };
            if let Some(b) = black {
                board.push(vertex(
                    color,
                    if b {
                        ItemKind::FilledCircle
                    } else {
                        ItemKind::Circle
                    },
                ));
            }
            if let Some(n) = numbers[y][x] {
                let kind = if n == -1 {
                    ItemKind::Text("?")
                } else {
                    ItemKind::Num(n)
                };
                board.push(vertex(
                    if black == Some(true) {
                        "white"
                    } else {
                        "black"
                    },
                    kind,
                ));
            }
        }
    }

    Ok(board)
}

#[cfg(test)]
mod tests {
    use super::solve;
    use crate::board::*;
    use crate::compare_board;
    use crate::uniqueness::Uniqueness;

    #[test]
    #[rustfmt::skip]
    fn test_solve() {
        compare_board!(
            solve("https://pzprxs.vercel.app/p?gravel/4/5/0000030u1j"),
            Board {
                kind: BoardKind::Empty,
                height: 9,
                width: 9,
                data: vec![
                    Item { y: 1, x: 11, color: "black", kind: ItemKind::Backslash },
                    Item { y: 3, x: 13, color: "black", kind: ItemKind::Backslash },
                    Item { y: 5, x: 15, color: "black", kind: ItemKind::Backslash },
                    Item { y: 7, x: 17, color: "black", kind: ItemKind::Backslash },
                    Item { y: 9, x: 7, color: "green", kind: ItemKind::Backslash },
                    Item { y: 11, x: 9, color: "green", kind: ItemKind::Backslash },
                    Item { y: 13, x: 11, color: "green", kind: ItemKind::Backslash },
                    Item { y: 9, x: 3, color: "green", kind: ItemKind::Backslash },
                    Item { y: 15, x: 9, color: "green", kind: ItemKind::Backslash },
                    Item { y: 11, x: 1, color: "black", kind: ItemKind::Backslash },
                    Item { y: 13, x: 3, color: "black", kind: ItemKind::Backslash },
                    Item { y: 15, x: 5, color: "black", kind: ItemKind::Backslash },
                    Item { y: 17, x: 7, color: "black", kind: ItemKind::Backslash },
                    Item { y: 1, x: 9, color: "black", kind: ItemKind::Slash },
                    Item { y: 3, x: 11, color: "green", kind: ItemKind::Slash },
                    Item { y: 9, x: 17, color: "black", kind: ItemKind::Slash },
                    Item { y: 3, x: 7, color: "black", kind: ItemKind::Slash },
                    Item { y: 5, x: 9, color: "green", kind: ItemKind::Slash },
                    Item { y: 11, x: 15, color: "black", kind: ItemKind::Slash },
                    Item { y: 5, x: 5, color: "black", kind: ItemKind::Slash },
                    Item { y: 7, x: 7, color: "green", kind: ItemKind::Slash },
                    Item { y: 13, x: 13, color: "black", kind: ItemKind::Slash },
                    Item { y: 7, x: 3, color: "black", kind: ItemKind::Slash },
                    Item { y: 9, x: 5, color: "green", kind: ItemKind::Slash },
                    Item { y: 13, x: 9, color: "green", kind: ItemKind::Slash },
                    Item { y: 15, x: 11, color: "black", kind: ItemKind::Slash },
                    Item { y: 9, x: 1, color: "black", kind: ItemKind::Slash },
                    Item { y: 11, x: 3, color: "green", kind: ItemKind::Slash },
                    Item { y: 15, x: 7, color: "green", kind: ItemKind::Slash },
                    Item { y: 17, x: 9, color: "black", kind: ItemKind::Slash },
                    Item { y: 2, x: 10, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 4, x: 12, color: "green", kind: ItemKind::Circle },
                    Item { y: 6, x: 14, color: "green", kind: ItemKind::Circle },
                    Item { y: 8, x: 16, color: "green", kind: ItemKind::Circle },
                    Item { y: 4, x: 8, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 6, x: 10, color: "green", kind: ItemKind::Circle },
                    Item { y: 8, x: 12, color: "green", kind: ItemKind::Circle },
                    Item { y: 10, x: 14, color: "green", kind: ItemKind::Circle },
                    Item { y: 6, x: 6, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 8, x: 8, color: "green", kind: ItemKind::Circle },
                    Item { y: 10, x: 10, color: "green", kind: ItemKind::Circle },
                    Item { y: 12, x: 12, color: "green", kind: ItemKind::Circle },
                    Item { y: 8, x: 4, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 10, x: 6, color: "green", kind: ItemKind::Circle },
                    Item { y: 12, x: 8, color: "green", kind: ItemKind::Circle },
                    Item { y: 14, x: 10, color: "green", kind: ItemKind::FilledCircle },
                    Item { y: 14, x: 10, color: "white", kind: ItemKind::Num(1) },
                    Item { y: 10, x: 2, color: "black", kind: ItemKind::Circle },
                    Item { y: 12, x: 4, color: "green", kind: ItemKind::Circle },
                    Item { y: 14, x: 6, color: "green", kind: ItemKind::Circle },
                    Item { y: 16, x: 8, color: "green", kind: ItemKind::Circle },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
