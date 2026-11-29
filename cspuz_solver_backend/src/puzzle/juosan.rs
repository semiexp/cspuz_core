use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs::graph;
use cspuz_rs_puzzles::puzzles::juosan;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let (borders, clues) = juosan::deserialize_problem(url).ok_or("invalid url")?;
    let is_vertical = juosan::solve_juosan(&borders, &clues);

    let (height, width) = borders.base_shape();
    let mut board = Board::new(
        BoardKind::Grid,
        height,
        width,
        check_uniqueness(&is_vertical),
    );
    board.add_borders(&borders, "black");

    if let Some(is_vertical) = &is_vertical {
        for y in 0..height {
            for x in 0..width {
                if let Some(b) = is_vertical[y][x] {
                    board.push(Item::cell(
                        y,
                        x,
                        "green",
                        if b {
                            ItemKind::VerticalWall
                        } else {
                            ItemKind::HorizontalWall
                        },
                    ));
                }
            }
        }
    }

    let rooms = graph::borders_to_rooms(&borders);
    assert_eq!(rooms.len(), clues.len());
    for i in 0..rooms.len() {
        if let Some(n) = clues[i] {
            let (y, x) = rooms[i][0];
            if n >= 0 {
                board.push(Item::cell(y, x, "black", ItemKind::NumUpperLeft(n)));
            } else {
                board.push(Item::cell(y, x, "black", ItemKind::Text("?")));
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
            solve("https://puzz.link/p?juosan/5/4/n7qgdcj324g233g"),
            Board {
                kind: BoardKind::Grid,
                height: 4,
                width: 5,
                data: vec![
                    Item { y: 1, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 3, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 6, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 8, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 3, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 8, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 1, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 6, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 7, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 8, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 8, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 1, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 1, x: 3, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 1, x: 5, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 1, x: 7, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 1, x: 9, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 3, x: 1, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 3, x: 3, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 3, x: 5, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 3, x: 7, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 3, x: 9, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 5, x: 1, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 5, x: 3, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 5, x: 5, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 5, x: 7, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 5, x: 9, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 7, x: 1, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 7, x: 3, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 7, x: 5, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 7, x: 7, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 7, x: 9, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 1, x: 1, color: "black", kind: ItemKind::NumUpperLeft(3) },
                    Item { y: 1, x: 3, color: "black", kind: ItemKind::NumUpperLeft(2) },
                    Item { y: 1, x: 7, color: "black", kind: ItemKind::NumUpperLeft(4) },
                    Item { y: 3, x: 9, color: "black", kind: ItemKind::NumUpperLeft(2) },
                    Item { y: 5, x: 3, color: "black", kind: ItemKind::NumUpperLeft(3) },
                    Item { y: 5, x: 5, color: "black", kind: ItemKind::NumUpperLeft(3) },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
