use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::oneup;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let borders = oneup::deserialize_problem(url).ok_or("invalid url")?;
    let ans = oneup::solve_oneup(&borders);
    let (height, width) = borders.base_shape();
    let mut board = Board::new(BoardKind::Grid, height, width, check_uniqueness(&ans));
    board.add_borders(&borders, "black");

    if let Some(ans) = ans {
        for (y, row) in ans.into_iter().enumerate() {
            for (x, cell) in row.into_iter().enumerate() {
                if let Some(n) = cell {
                    board.push(Item::cell(y, x, "green", ItemKind::Num(n)));
                }
            }
        }
    }
    Ok(board)
}
