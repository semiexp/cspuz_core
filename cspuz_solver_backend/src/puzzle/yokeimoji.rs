use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::yokeimoji;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let problem = yokeimoji::deserialize_problem(url).ok_or("invalid url")?;
    let is_black = yokeimoji::solve_yokeimoji(&problem);

    let height = problem.len();
    let width = problem[0].len();
    let mut board = Board::new(BoardKind::Grid, height, width, check_uniqueness(&is_black));

    for y in 0..height {
        for x in 0..width {
            let letter = ItemKind::TextString(problem[y][x].to_string());
            match is_black.as_ref().and_then(|ans| ans[y][x]) {
                Some(true) => {
                    board.push(Item::cell(y, x, "green", ItemKind::Fill));
                    board.push(Item::cell(y, x, "white", letter));
                }
                Some(false) => {
                    board.push(Item::cell(y, x, "black", letter));
                    board.push(Item::cell(y, x, "green", ItemKind::Dot));
                }
                None => board.push(Item::cell(y, x, "black", letter)),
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
            solve("https://pzprxs.vercel.app/p?yokeimoji/5/5/.-1a-1cdd-1a-1ad-1a-1a-1a.d-1c-1a-1ad-1a-1a.d.-1ad./"),
            Board {
                kind: BoardKind::Grid,
                height: 5,
                width: 5,
                data: vec![
                    Item { y: 1, x: 1, color: "green", kind: ItemKind::Fill },
                    Item { y: 1, x: 1, color: "white", kind: ItemKind::TextString("ー".to_string()) },
                    Item { y: 1, x: 3, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 1, x: 3, color: "green", kind: ItemKind::Dot },
                    Item { y: 1, x: 5, color: "black", kind: ItemKind::TextString("イ".to_string()) },
                    Item { y: 1, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 1, x: 7, color: "black", kind: ItemKind::TextString("ン".to_string()) },
                    Item { y: 1, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 1, x: 9, color: "green", kind: ItemKind::Fill },
                    Item { y: 1, x: 9, color: "white", kind: ItemKind::TextString("ン".to_string()) },
                    Item { y: 3, x: 1, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 3, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 3, x: 3, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 3, x: 3, color: "green", kind: ItemKind::Dot },
                    Item { y: 3, x: 5, color: "black", kind: ItemKind::TextString("ン".to_string()) },
                    Item { y: 3, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 3, x: 7, color: "green", kind: ItemKind::Fill },
                    Item { y: 3, x: 7, color: "white", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 3, x: 9, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 3, x: 9, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 1, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 5, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 3, color: "black", kind: ItemKind::TextString("ー".to_string()) },
                    Item { y: 5, x: 3, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 5, color: "green", kind: ItemKind::Fill },
                    Item { y: 5, x: 5, color: "white", kind: ItemKind::TextString("ン".to_string()) },
                    Item { y: 5, x: 7, color: "black", kind: ItemKind::TextString("イ".to_string()) },
                    Item { y: 5, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 9, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 5, x: 9, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 1, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 7, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 3, color: "black", kind: ItemKind::TextString("ン".to_string()) },
                    Item { y: 7, x: 3, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 5, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 7, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 7, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 7, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 9, color: "black", kind: ItemKind::TextString("ー".to_string()) },
                    Item { y: 7, x: 9, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 1, color: "black", kind: ItemKind::TextString("ン".to_string()) },
                    Item { y: 9, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 3, color: "green", kind: ItemKind::Fill },
                    Item { y: 9, x: 3, color: "white", kind: ItemKind::TextString("ー".to_string()) },
                    Item { y: 9, x: 5, color: "black", kind: ItemKind::TextString("ア".to_string()) },
                    Item { y: 9, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 7, color: "black", kind: ItemKind::TextString("ン".to_string()) },
                    Item { y: 9, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 9, color: "green", kind: ItemKind::Fill },
                    Item { y: 9, x: 9, color: "white", kind: ItemKind::TextString("ー".to_string()) },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
