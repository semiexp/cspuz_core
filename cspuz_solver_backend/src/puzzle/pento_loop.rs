use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs::polyomino::pentominoes_ids;
use cspuz_rs_puzzles::puzzles::pento_loop;

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let problem = pento_loop::deserialize_problem(url).ok_or("invalid url")?;
    let height = problem.len();
    let width = problem.first().ok_or("invalid url")?.len();
    if width == 0 {
        return Err("invalid url");
    }
    let ans = pento_loop::solve_pento_loop(&problem);
    let mut board = Board::new(BoardKind::Grid, height, width, check_uniqueness(&ans));

    let piece_ids = pentominoes_ids();
    let mut skip_line = vec![vec![false; width]; height];
    for y in 0..height {
        for x in 0..width {
            if let Some(id) = problem[y][x] {
                skip_line[y][x] = true;
                board.push(Item::cell(y, x, "#cccccc", ItemKind::Block));
                board.push(Item::cell(
                    y,
                    x,
                    "black",
                    if id >= 0 {
                        ItemKind::TextString(piece_ids[id as usize].to_string())
                    } else {
                        ItemKind::Text("?")
                    },
                ));
            } else if let Some((_, is_black)) = &ans {
                if let Some(b) = is_black[y][x] {
                    skip_line[y][x] = b;
                    board.push(Item::cell(
                        y,
                        x,
                        "green",
                        if b { ItemKind::Block } else { ItemKind::Dot },
                    ));
                }
            }
        }
    }

    if let Some((is_line, _)) = &ans {
        board.add_lines_irrefutable_facts(is_line, "green", Some(&skip_line));
    }

    Ok(board)
}
