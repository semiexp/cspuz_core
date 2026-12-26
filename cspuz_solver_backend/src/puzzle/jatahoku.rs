use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::jatahoku;

fn sum_item(clue: i32) -> ItemKind {
    match clue {
        -2 => ItemKind::Text("?"),
        -3 => ItemKind::Text("??"),
        n => ItemKind::Num(n),
    }
}

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let problem = jatahoku::deserialize_problem(url).ok_or("invalid url")?;
    let ans = jatahoku::solve_jatahoku(&problem);
    let (h, w) = problem.borders.base_shape();
    let top = problem.sums_up.iter().map(Vec::len).max().unwrap().max(1);
    let left = problem.sums_left.iter().map(Vec::len).max().unwrap().max(1);
    let mut board = Board::new(
        BoardKind::Empty,
        top + h + 1,
        left + w + 1,
        check_uniqueness(&ans),
    );
    board.push(Item::cell(
        top - 1,
        left - 1,
        "black",
        ItemKind::TextString(format!("[1-{}]", problem.k)),
    ));
    for (x, sums) in problem.sums_up.iter().enumerate() {
        for (i, &n) in sums.iter().enumerate() {
            board.push(Item::cell(
                top - sums.len() + i,
                left + x,
                "black",
                sum_item(n),
            ));
        }
        if let Some(n) = problem.visible_down[x] {
            board.push(Item::cell(top + h, left + x, "black", ItemKind::Num(n)));
        }
    }
    for (y, sums) in problem.sums_left.iter().enumerate() {
        for (i, &n) in sums.iter().enumerate() {
            board.push(Item::cell(
                top + y,
                left - sums.len() + i,
                "black",
                sum_item(n),
            ));
        }
        if let Some(n) = problem.visible_right[y] {
            board.push(Item::cell(top + y, left + w, "black", ItemKind::Num(n)));
        }
    }

    board.add_grid(top, left, h, w);
    for y in 0..h {
        for x in 0..w {
            let (cy, cx) = (top + y, left + x);
            if y + 1 < h && problem.borders.horizontal[y][x] {
                board.push(Item {
                    y: cy * 2 + 2,
                    x: cx * 2 + 1,
                    color: "black",
                    kind: ItemKind::BoldWall,
                });
            }
            if x + 1 < w && problem.borders.vertical[y][x] {
                board.push(Item {
                    y: cy * 2 + 1,
                    x: cx * 2 + 2,
                    color: "black",
                    kind: ItemKind::BoldWall,
                });
            }
            if let Some(clue) = problem.tapa_clues[y][x] {
                board.push(Item::cell(cy, cx, "#cccccc", ItemKind::Fill));
                board.push(Item::cell(cy, cx, "black", ItemKind::TapaClue(clue)));
            } else if let Some(n) = problem.given_numbers[y][x] {
                board.push(Item::cell(cy, cx, "black", ItemKind::Num(n)));
            } else if let Some(n) = ans.as_ref().and_then(|a| a[y][x]) {
                let kind = if n == 0 {
                    ItemKind::Dot
                } else {
                    ItemKind::Num(n)
                };
                board.push(Item::cell(cy, cx, "green", kind));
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
            solve("https://pzprxs.vercel.app/p?jatahoku/6/6/4/4444440fo3u0/vz8_g7_zi_g15_z8_/vz6_n4_n2_n4_n2_n8_zd_n1_n9_zc_n3_n3_z5_n3_z2_/"),
            Board {
                kind: BoardKind::Empty,
                height: 10,
                width: 9,
                data: vec![
                    Item { y: 5, x: 3, color: "black", kind: ItemKind::TextString("[1-4]".to_string()) },
                    Item { y: 1, x: 9, color: "black", kind: ItemKind::Num(4) },
                    Item { y: 3, x: 9, color: "black", kind: ItemKind::Num(2) },
                    Item { y: 5, x: 9, color: "black", kind: ItemKind::Num(4) },
                    Item { y: 19, x: 9, color: "black", kind: ItemKind::Num(3) },
                    Item { y: 3, x: 11, color: "black", kind: ItemKind::Num(8) },
                    Item { y: 5, x: 11, color: "black", kind: ItemKind::Num(2) },
                    Item { y: 19, x: 11, color: "black", kind: ItemKind::Num(3) },
                    Item { y: 11, x: 1, color: "black", kind: ItemKind::Num(9) },
                    Item { y: 11, x: 3, color: "black", kind: ItemKind::Num(1) },
                    Item { y: 13, x: 17, color: "black", kind: ItemKind::Num(3) },
                    Item { y: 6, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 7, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 11, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 13, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 15, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 8, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 8, x: 15, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 10, x: 15, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 12, x: 15, color: "black", kind: ItemKind::Wall },
                    Item { y: 14, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 14, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 14, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 14, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 14, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 14, x: 15, color: "black", kind: ItemKind::Wall },
                    Item { y: 16, x: 5, color: "black", kind: ItemKind::Wall },
                    Item { y: 16, x: 7, color: "black", kind: ItemKind::Wall },
                    Item { y: 16, x: 9, color: "black", kind: ItemKind::Wall },
                    Item { y: 16, x: 11, color: "black", kind: ItemKind::Wall },
                    Item { y: 16, x: 13, color: "black", kind: ItemKind::Wall },
                    Item { y: 16, x: 15, color: "black", kind: ItemKind::Wall },
                    Item { y: 18, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 18, x: 7, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 18, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 18, x: 11, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 18, x: 13, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 18, x: 15, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 14, color: "black", kind: ItemKind::Wall },
                    Item { y: 7, x: 16, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 14, color: "black", kind: ItemKind::Wall },
                    Item { y: 9, x: 16, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 11, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 11, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 14, color: "black", kind: ItemKind::Wall },
                    Item { y: 11, x: 16, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 14, color: "black", kind: ItemKind::Wall },
                    Item { y: 13, x: 16, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 15, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 15, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 15, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 15, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 15, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 15, x: 14, color: "black", kind: ItemKind::Wall },
                    Item { y: 15, x: 16, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 17, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 17, x: 6, color: "black", kind: ItemKind::Wall },
                    Item { y: 17, x: 8, color: "black", kind: ItemKind::Wall },
                    Item { y: 17, x: 10, color: "black", kind: ItemKind::Wall },
                    Item { y: 17, x: 12, color: "black", kind: ItemKind::Wall },
                    Item { y: 17, x: 14, color: "black", kind: ItemKind::Wall },
                    Item { y: 17, x: 16, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 5, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 7, x: 7, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 7, x: 10, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 9, color: "green", kind: ItemKind::Num(4) },
                    Item { y: 7, x: 11, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 13, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 7, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 10, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 10, x: 7, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 7, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 10, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 10, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 9, color: "#cccccc", kind: ItemKind::Fill },
                    Item { y: 9, x: 9, color: "black", kind: ItemKind::TapaClue([7, -1, -1, -1]) },
                    Item { y: 10, x: 11, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 11, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 10, x: 13, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 13, color: "green", kind: ItemKind::Num(4) },
                    Item { y: 10, x: 15, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 15, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 11, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 11, x: 7, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 11, x: 10, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 11, x: 9, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 11, x: 11, color: "green", kind: ItemKind::Num(4) },
                    Item { y: 11, x: 13, color: "green", kind: ItemKind::Dot },
                    Item { y: 11, x: 15, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 14, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 5, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 14, x: 7, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 7, color: "green", kind: ItemKind::Num(4) },
                    Item { y: 14, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 10, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 9, color: "green", kind: ItemKind::Dot },
                    Item { y: 14, x: 11, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 11, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 14, x: 13, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 13, color: "green", kind: ItemKind::Dot },
                    Item { y: 14, x: 15, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 13, x: 15, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 15, x: 5, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 15, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 10, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 15, x: 9, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 15, x: 11, color: "#cccccc", kind: ItemKind::Fill },
                    Item { y: 15, x: 11, color: "black", kind: ItemKind::TapaClue([1, 5, -1, -1]) },
                    Item { y: 15, x: 13, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 15, x: 15, color: "green", kind: ItemKind::Num(4) },
                    Item { y: 17, x: 5, color: "green", kind: ItemKind::Num(4) },
                    Item { y: 17, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 17, x: 10, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 17, x: 9, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 17, x: 11, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 17, x: 13, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 17, x: 15, color: "green", kind: ItemKind::Dot },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
