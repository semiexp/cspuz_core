use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::ruleofthree;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let problem = ruleofthree::deserialize_problem(url).ok_or("invalid url")?;
    let ans = ruleofthree::solve_ruleofthree(&problem);

    let height = problem.len();
    let width = problem[0].len();
    let mut board = Board::new(BoardKind::Grid, height, width, check_uniqueness(&ans));
    for y in 0..height {
        for x in 0..width {
            if problem[y][x] {
                board.push(Item::cell(y, x, "black", ItemKind::Fill));
            } else if let Some((horizontal, vertical)) = &ans {
                for (value, solid, dotted) in [
                    (
                        horizontal[y][x],
                        ItemKind::HorizontalWall,
                        ItemKind::DottedHorizontalWall,
                    ),
                    (
                        vertical[y][x],
                        ItemKind::VerticalWall,
                        ItemKind::DottedVerticalWall,
                    ),
                ] {
                    match value {
                        Some(true) => board.push(Item::cell(y, x, "green", solid)),
                        Some(false) => (),
                        None => board.push(Item::cell(y, x, "green", dotted)),
                    }
                }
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
            solve("https://pzprxs.vercel.app/p?ruleofthree/6/5/0o100o"),
            Board {
                kind: BoardKind::Grid,
                height: 5,
                width: 6,
                data: vec![
                    Item { y: 1, x: 1, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 1, x: 3, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 1, x: 5, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 1, x: 7, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 1, x: 9, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 1, x: 11, color: "black", kind: ItemKind::Fill },
                    Item { y: 3, x: 1, color: "black", kind: ItemKind::Fill },
                    Item { y: 3, x: 3, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 3, x: 3, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 3, x: 5, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 3, x: 7, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 3, x: 7, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 3, x: 9, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 3, x: 11, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 5, x: 1, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 5, x: 3, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 5, x: 5, color: "black", kind: ItemKind::Fill },
                    Item { y: 5, x: 7, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 5, x: 9, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 5, x: 11, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 7, x: 1, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 7, x: 3, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 7, x: 5, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 7, x: 7, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 7, x: 9, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 7, x: 11, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 9, x: 1, color: "green", kind: ItemKind::VerticalWall },
                    Item { y: 9, x: 3, color: "black", kind: ItemKind::Fill },
                    Item { y: 9, x: 5, color: "black", kind: ItemKind::Fill },
                    Item { y: 9, x: 7, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 9, x: 9, color: "green", kind: ItemKind::HorizontalWall },
                    Item { y: 9, x: 11, color: "green", kind: ItemKind::HorizontalWall },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
