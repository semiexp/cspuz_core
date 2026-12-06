use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::nikuzuke;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let (orthogonal, diagonal, numbers) =
        nikuzuke::deserialize_problem(url).ok_or("invalid url")?;
    let borders = nikuzuke::solve_nikuzuke(&orthogonal, &diagonal, &numbers);
    let height = numbers.len();
    let width = numbers[0].len();
    let mut board = Board::new(
        BoardKind::ColoredGrid("#cccccc"),
        height,
        width,
        check_uniqueness(&borders),
    );

    for y in 0..height {
        for x in 0..width {
            if y + 1 < height && orthogonal.horizontal[y][x] {
                board.push(Item {
                    y: y * 2 + 2,
                    x: x * 2 + 1,
                    color: "gray",
                    kind: ItemKind::Line,
                });
            }
            if x + 1 < width && orthogonal.vertical[y][x] {
                board.push(Item {
                    y: y * 2 + 1,
                    x: x * 2 + 2,
                    color: "gray",
                    kind: ItemKind::Line,
                });
            }
        }
    }
    for (y, row) in diagonal.iter().enumerate() {
        for (x, &connection) in row.iter().enumerate() {
            for (bit, kind) in [(1, ItemKind::Backslash), (2, ItemKind::Slash)] {
                if connection.unwrap_or(0) & bit != 0 {
                    board.push(Item {
                        y: (y - 1) * 2 + 2,
                        x: (x - 1) * 2 + 2,
                        color: "gray",
                        kind,
                    });
                }
            }
        }
    }
    for (y, row) in numbers.iter().enumerate() {
        for (x, &clue) in row.iter().enumerate() {
            if let Some(n) = clue {
                let kind = if n == -1 {
                    ItemKind::Text("?")
                } else {
                    ItemKind::Num(n)
                };
                board.push(Item::cell(y, x, "black", kind));
            }
        }
    }
    board.add_borders_as_answer(borders.as_ref());
    Ok(board)
}

#[cfg(test)]
mod tests {
    use crate::board::*;
    use crate::compare_board_and_check_no_solution_case;
    use crate::uniqueness::Uniqueness;

    #[test]
    #[rustfmt::skip]
    fn test_solve() {
        compare_board_and_check_no_solution_case!(
            crate::decode_and_solve(b"https://pzprxs.vercel.app/p?nikuzuke/5/4/0000080n8bichbl.p3g4i54g"),
            Board {
                kind: BoardKind::ColoredGrid("#cccccc"),
                height: 4,
                width: 5,
                data: vec![
                    Item { y: 4, x: 3, color: "gray", kind: ItemKind::Line },
                    Item { y: 2, x: 4, color: "gray", kind: ItemKind::Backslash },
                    Item { y: 2, x: 4, color: "gray", kind: ItemKind::Slash },
                    Item { y: 2, x: 8, color: "gray", kind: ItemKind::Backslash },
                    Item { y: 4, x: 8, color: "gray", kind: ItemKind::Slash },
                    Item { y: 6, x: 6, color: "gray", kind: ItemKind::Backslash },
                    Item { y: 1, x: 1, color: "black", kind: ItemKind::Text("?") },
                    Item { y: 5, x: 3, color: "black", kind: ItemKind::Num(3) },
                    Item { y: 5, x: 7, color: "black", kind: ItemKind::Num(4) },
                    Item { y: 7, x: 5, color: "black", kind: ItemKind::Num(5) },
                    Item { y: 7, x: 7, color: "black", kind: ItemKind::Num(4) },
                    Item { y: 2, x: 1, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 2, color: "green", kind: ItemKind::Cross },
                    Item { y: 2, x: 3, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 5, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 7, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 8, color: "green", kind: ItemKind::Cross },
                    Item { y: 2, x: 9, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 3, x: 2, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 3, color: "green", kind: ItemKind::Cross },
                    Item { y: 3, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 5, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 6, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 7, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 8, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 9, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 5, x: 2, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 3, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 5, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 7, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 8, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 9, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 2, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 4, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 8, color: "green", kind: ItemKind::Cross },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
