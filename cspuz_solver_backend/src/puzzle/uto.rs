use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::uto::{self, Shape, UtoCell};

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let problem = uto::deserialize_problem(url).ok_or("invalid url")?;
    let ans = uto::solve_uto(&problem);
    let height = problem.len();
    let width = problem[0].len();
    let mut board = Board::new(
        BoardKind::ColoredGrid("#cccccc"),
        height,
        width,
        check_uniqueness(&ans),
    );
    for y in 0..height {
        for x in 0..width {
            let (shape, areas) = match problem[y][x] {
                UtoCell::Empty => continue,
                UtoCell::Unused => {
                    board.push(Item::cell(y, x, "black", ItemKind::Fill));
                    continue;
                }
                UtoCell::Clue { shape, areas } => (shape, areas),
            };
            let (color, square) = match shape {
                Some(Shape::U) => ("black", ItemKind::Block),
                Some(Shape::O) => ("#bbbbbb", ItemKind::Block),
                Some(Shape::T) => ("black", ItemKind::Square),
                None => ("black", ItemKind::Text("⬚")),
            };
            board.push(Item::cell(y, x, color, square));
            if areas == [None, None] {
                continue;
            }
            if shape == Some(Shape::O) {
                if let Some(n) = areas[0].or(areas[1]) {
                    board.push(Item::cell(y, x, "black", ItemKind::Num(n)));
                }
            } else {
                let text_color = if shape == Some(Shape::U) {
                    "white"
                } else {
                    "black"
                };
                let [a, b] = areas.map(|n| n.unwrap_or(-2));
                board.push(Item::cell(
                    y,
                    x,
                    text_color,
                    ItemKind::TapaClue([a, b, -1, -1]),
                ));
            }
        }
    }
    board.add_borders_as_answer(ans.as_ref());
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
            solve("https://pzprxs.vercel.app/p?uto/6/6/idhbbhcckchdgl41n91z3o3k3o52l"),
            Board {
                kind: BoardKind::ColoredGrid("#cccccc"),
                height: 6,
                width: 6,
                data: vec![
                    Item { y: 1, x: 7, color: "black", kind: ItemKind::Square },
                    Item { y: 1, x: 7, color: "black", kind: ItemKind::TapaClue([4, 1, -1, -1]) },
                    Item { y: 3, x: 5, color: "black", kind: ItemKind::Block },
                    Item { y: 3, x: 5, color: "white", kind: ItemKind::TapaClue([9, 1, -1, -1]) },
                    Item { y: 3, x: 11, color: "black", kind: ItemKind::Block },
                    Item { y: 5, x: 9, color: "#bbbbbb", kind: ItemKind::Block },
                    Item { y: 7, x: 3, color: "#bbbbbb", kind: ItemKind::Block },
                    Item { y: 7, x: 3, color: "black", kind: ItemKind::Num(3) },
                    Item { y: 9, x: 1, color: "black", kind: ItemKind::Text("⬚") },
                    Item { y: 9, x: 1, color: "black", kind: ItemKind::TapaClue([3, -2, -1, -1]) },
                    Item { y: 9, x: 7, color: "#bbbbbb", kind: ItemKind::Block },
                    Item { y: 9, x: 7, color: "black", kind: ItemKind::Num(3) },
                    Item { y: 11, x: 5, color: "black", kind: ItemKind::Square },
                    Item { y: 11, x: 5, color: "black", kind: ItemKind::TapaClue([5, 2, -1, -1]) },
                    Item { y: 2, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 1, x: 2, color: "green", kind: ItemKind::Cross },
                    Item { y: 2, x: 3, color: "green", kind: ItemKind::Cross },
                    Item { y: 1, x: 4, color: "green", kind: ItemKind::Cross },
                    Item { y: 2, x: 5, color: "green", kind: ItemKind::Cross },
                    Item { y: 1, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 7, color: "green", kind: ItemKind::Cross },
                    Item { y: 1, x: 8, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 9, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 10, color: "green", kind: ItemKind::Cross },
                    Item { y: 2, x: 11, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 3, x: 2, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 3, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 4, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 5, color: "green", kind: ItemKind::Cross },
                    Item { y: 3, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 7, color: "green", kind: ItemKind::Cross },
                    Item { y: 3, x: 8, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 9, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 10, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 11, color: "green", kind: ItemKind::Cross },
                    Item { y: 6, x: 1, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 2, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 3, color: "green", kind: ItemKind::Cross },
                    Item { y: 5, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 5, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 7, color: "green", kind: ItemKind::Cross },
                    Item { y: 5, x: 8, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 9, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 10, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 11, color: "green", kind: ItemKind::Cross },
                    Item { y: 8, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 2, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 8, x: 3, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 8, x: 5, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 8, x: 7, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 8, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 8, x: 9, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 10, color: "green", kind: ItemKind::Cross },
                    Item { y: 8, x: 11, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 10, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 9, x: 2, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 10, x: 3, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 10, x: 5, color: "green", kind: ItemKind::Cross },
                    Item { y: 9, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 10, x: 7, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 8, color: "green", kind: ItemKind::Cross },
                    Item { y: 10, x: 9, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 10, color: "green", kind: ItemKind::Cross },
                    Item { y: 10, x: 11, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 11, x: 2, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 11, x: 4, color: "green", kind: ItemKind::Cross },
                    Item { y: 11, x: 6, color: "green", kind: ItemKind::Cross },
                    Item { y: 11, x: 8, color: "green", kind: ItemKind::Cross },
                    Item { y: 11, x: 10, color: "green", kind: ItemKind::Cross },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
