use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::tentaisho;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let (dots, holes) = tentaisho::deserialize_problem(url).ok_or("invalid url")?;
    let ans = tentaisho::solve_tentaisho(&dots, holes.as_deref());
    let height = (dots.len() + 1) / 2;
    let width = (dots[0].len() + 1) / 2;
    let mut board = Board::new(
        BoardKind::ColoredGrid("#cccccc"),
        height,
        width,
        check_uniqueness(&ans),
    );
    if let Some(holes) = holes {
        for y in 0..height {
            for x in 0..width {
                if holes[y][x] {
                    board.push(Item::cell(y, x, "black", ItemKind::Fill));
                }
            }
        }
    }
    board.add_borders_as_answer(ans.as_ref());
    for y in 0..dots.len() {
        for x in 0..dots[0].len() {
            let kind = match dots[y][x] {
                Some(0) => ItemKind::SmallCircle,
                Some(1) => ItemKind::SmallFilledCircle,
                _ => continue,
            };
            board.push(Item {
                y: y + 1,
                x: x + 1,
                color: "black",
                kind,
            });
        }
    }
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
            crate::decode_and_solve(b"https://puzz.link/p?tentaisho/3/2/j3eg0g"),
            Board {
                kind: BoardKind::ColoredGrid("#cccccc"),
                height: 2,
                width: 3,
                data: vec![
                    Item { y: 3, x: 5, color: "black", kind: ItemKind::Fill },
                    Item { y: 2, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 1, x: 2, color: "green", kind: ItemKind::Cross },
                    Item { y: 2, x: 3, color: "green", kind: ItemKind::Cross },
                    Item { y: 1, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 5, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 2, color: "green", kind: ItemKind::Cross },
                    Item { y: 3, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 5, color: "black", kind: ItemKind::SmallFilledCircle },
                    Item { y: 2, x: 2, color: "black", kind: ItemKind::SmallCircle },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
