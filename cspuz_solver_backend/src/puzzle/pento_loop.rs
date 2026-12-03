use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::polyomino::named_pentominoes;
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

    let pieces = named_pentominoes();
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
                        ItemKind::TextString(pieces[id as usize].0.to_string())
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
            solve("https://opt-pan.github.io/penpa-edit/#m=solve&p=vZTfb5swEMff+Sume/YDkB9L/JZ1zV66rNuyRZWFIiehDSuJOwNr5yj923s+MxFD9jBNqiyfjg+H/cXcl+JnJXXKRjh6IxayCEevH9OMwzHNsB7zrMxT/oZNqnKrNCaMfZpO2a3MizQQdVUSCIiAQYwzguQZ1mq3yuBZwG/5I8uzPXJIgoP5wg9myUVyZOZbk46a9Cs/YJzxA/R7wAVcA2qzazIY9FtgHFqwaEAURpZ8/0NwpYjWu6E4pRhTnON2zPQovqcYUhxQvKKaS4oLihcU+xSHVPPWCg4CEQ/p/JoxeN1rPHs8WShUviwqfSvXKfBSVykjtK92q1QDp+/lUK7UA34Sryy72yudNnda5enmzoeufqX0prX4o8xzD7he89A60+vcR6XOvGuptXr0yE6WWw+sZImdWWyzB3+ldF/6AkrpS5T3srXbrnnnYwBPQFOgF4YsxvM9mDE3E2Y+YG+ddDkzn7FvP3Izs20rALuOWoeKYkwvm3RB92124WAUYj6rc0xvMHXnsrxy5JoLM7e2YeYdPW1T2KlfKNXpsNfOaAhOjsPdKaqNuq/q2sh6YUJy60fOaO41mm3qNNvsjGb7Kv+t+fTn0BI8To7uU4T/9Nd4Bcc/1WZTuvHbSS8hPuM5pGfNVfOOv5B3nGQ37JoJ6Rk/IW1bClHXVQg7xkL2F2/ZVdv2sqraDrNbdUxmtzr1mUiCFw==&a=RZFRDgQhCEPvMt98iArKWTZ7/2tsO9VsMqkvUIoTP5/HW3sM6tCelAUZLA7WxqYUZHbKgAS7MSHJ7goKLZuNzYAiFQOqnq9xTzdvw1h62edh1DwOo9Yu4/Ql9gb2wzgd8y8z52TyvJnM8zyM8+T0bb0uTWSSyqaSR7ehLNBUEgpT94E9tBX2kA+m0BaYQjsCXflAKR/sqZSATxOgPBPLUrfKfidASzfIeWdBS7OZdxa0tqhs6z8wuOWDfau71vWBtrbBXtoGe6kL++kWn0tXAB4jXXwLvuj/+/4A"),
            Board {
                kind: BoardKind::Grid,
                height: 8,
                width: 8,
                data: vec![
                    Item { y: 1, x: 1, color: "green", kind: ItemKind::Block },
                    Item { y: 1, x: 3, color: "green", kind: ItemKind::Block },
                    Item { y: 1, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 1, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 1, x: 9, color: "green", kind: ItemKind::Block },
                    Item { y: 1, x: 11, color: "green", kind: ItemKind::Block },
                    Item { y: 1, x: 13, color: "green", kind: ItemKind::Dot },
                    Item { y: 1, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 3, x: 1, color: "green", kind: ItemKind::Block },
                    Item { y: 3, x: 3, color: "green", kind: ItemKind::Block },
                    Item { y: 3, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 3, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 3, x: 9, color: "green", kind: ItemKind::Block },
                    Item { y: 3, x: 11, color: "#cccccc", kind: ItemKind::Block },
                    Item { y: 3, x: 11, color: "black", kind: ItemKind::TextString("P".to_string()) },
                    Item { y: 3, x: 13, color: "green", kind: ItemKind::Dot },
                    Item { y: 3, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 1, color: "green", kind: ItemKind::Block },
                    Item { y: 5, x: 3, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 9, color: "#cccccc", kind: ItemKind::Block },
                    Item { y: 5, x: 9, color: "black", kind: ItemKind::TextString("P".to_string()) },
                    Item { y: 5, x: 11, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 13, color: "green", kind: ItemKind::Dot },
                    Item { y: 5, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 3, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 9, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 11, color: "green", kind: ItemKind::Dot },
                    Item { y: 7, x: 13, color: "green", kind: ItemKind::Block },
                    Item { y: 7, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 3, color: "green", kind: ItemKind::Block },
                    Item { y: 9, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 9, color: "green", kind: ItemKind::Dot },
                    Item { y: 9, x: 11, color: "green", kind: ItemKind::Block },
                    Item { y: 9, x: 13, color: "green", kind: ItemKind::Block },
                    Item { y: 9, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 11, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 11, x: 3, color: "green", kind: ItemKind::Block },
                    Item { y: 11, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 11, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 11, x: 9, color: "#cccccc", kind: ItemKind::Block },
                    Item { y: 11, x: 9, color: "black", kind: ItemKind::TextString("W".to_string()) },
                    Item { y: 11, x: 11, color: "green", kind: ItemKind::Block },
                    Item { y: 11, x: 13, color: "green", kind: ItemKind::Dot },
                    Item { y: 11, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 13, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 13, x: 3, color: "green", kind: ItemKind::Block },
                    Item { y: 13, x: 5, color: "green", kind: ItemKind::Block },
                    Item { y: 13, x: 7, color: "#cccccc", kind: ItemKind::Block },
                    Item { y: 13, x: 7, color: "black", kind: ItemKind::TextString("V".to_string()) },
                    Item { y: 13, x: 9, color: "green", kind: ItemKind::Dot },
                    Item { y: 13, x: 11, color: "green", kind: ItemKind::Dot },
                    Item { y: 13, x: 13, color: "green", kind: ItemKind::Dot },
                    Item { y: 13, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 1, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 3, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 5, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 7, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 9, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 11, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 13, color: "green", kind: ItemKind::Dot },
                    Item { y: 15, x: 15, color: "green", kind: ItemKind::Dot },
                    Item { y: 2, x: 5, color: "green", kind: ItemKind::Line },
                    Item { y: 2, x: 7, color: "green", kind: ItemKind::Line },
                    Item { y: 2, x: 13, color: "green", kind: ItemKind::Line },
                    Item { y: 2, x: 15, color: "green", kind: ItemKind::Line },
                    Item { y: 4, x: 5, color: "green", kind: ItemKind::Line },
                    Item { y: 4, x: 7, color: "green", kind: ItemKind::Line },
                    Item { y: 4, x: 13, color: "green", kind: ItemKind::Line },
                    Item { y: 4, x: 15, color: "green", kind: ItemKind::Line },
                    Item { y: 6, x: 3, color: "green", kind: ItemKind::Line },
                    Item { y: 6, x: 5, color: "green", kind: ItemKind::Cross },
                    Item { y: 6, x: 7, color: "green", kind: ItemKind::Line },
                    Item { y: 6, x: 11, color: "green", kind: ItemKind::Line },
                    Item { y: 6, x: 15, color: "green", kind: ItemKind::Line },
                    Item { y: 8, x: 1, color: "green", kind: ItemKind::Line },
                    Item { y: 8, x: 5, color: "green", kind: ItemKind::Line },
                    Item { y: 8, x: 7, color: "green", kind: ItemKind::Cross },
                    Item { y: 8, x: 9, color: "green", kind: ItemKind::Line },
                    Item { y: 8, x: 15, color: "green", kind: ItemKind::Line },
                    Item { y: 10, x: 1, color: "green", kind: ItemKind::Line },
                    Item { y: 10, x: 5, color: "green", kind: ItemKind::Line },
                    Item { y: 10, x: 7, color: "green", kind: ItemKind::Line },
                    Item { y: 10, x: 15, color: "green", kind: ItemKind::Line },
                    Item { y: 12, x: 1, color: "green", kind: ItemKind::Line },
                    Item { y: 12, x: 13, color: "green", kind: ItemKind::Line },
                    Item { y: 12, x: 15, color: "green", kind: ItemKind::Cross },
                    Item { y: 14, x: 1, color: "green", kind: ItemKind::Line },
                    Item { y: 14, x: 9, color: "green", kind: ItemKind::Line },
                    Item { y: 14, x: 11, color: "green", kind: ItemKind::Line },
                    Item { y: 14, x: 13, color: "green", kind: ItemKind::Cross },
                    Item { y: 14, x: 15, color: "green", kind: ItemKind::Line },
                    Item { y: 1, x: 6, color: "green", kind: ItemKind::Line },
                    Item { y: 1, x: 14, color: "green", kind: ItemKind::Line },
                    Item { y: 3, x: 6, color: "green", kind: ItemKind::Cross },
                    Item { y: 3, x: 14, color: "green", kind: ItemKind::Cross },
                    Item { y: 5, x: 4, color: "green", kind: ItemKind::Line },
                    Item { y: 5, x: 6, color: "green", kind: ItemKind::Cross },
                    Item { y: 5, x: 12, color: "green", kind: ItemKind::Line },
                    Item { y: 5, x: 14, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 2, color: "green", kind: ItemKind::Line },
                    Item { y: 7, x: 4, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 6, color: "green", kind: ItemKind::Line },
                    Item { y: 7, x: 8, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 10, color: "green", kind: ItemKind::Line },
                    Item { y: 9, x: 6, color: "green", kind: ItemKind::Cross },
                    Item { y: 9, x: 8, color: "green", kind: ItemKind::Line },
                    Item { y: 11, x: 6, color: "green", kind: ItemKind::Line },
                    Item { y: 11, x: 14, color: "green", kind: ItemKind::Line },
                    Item { y: 13, x: 10, color: "green", kind: ItemKind::Line },
                    Item { y: 13, x: 12, color: "green", kind: ItemKind::Cross },
                    Item { y: 13, x: 14, color: "green", kind: ItemKind::Line },
                    Item { y: 15, x: 2, color: "green", kind: ItemKind::Line },
                    Item { y: 15, x: 4, color: "green", kind: ItemKind::Line },
                    Item { y: 15, x: 6, color: "green", kind: ItemKind::Line },
                    Item { y: 15, x: 8, color: "green", kind: ItemKind::Line },
                    Item { y: 15, x: 10, color: "green", kind: ItemKind::Cross },
                    Item { y: 15, x: 12, color: "green", kind: ItemKind::Line },
                    Item { y: 15, x: 14, color: "green", kind: ItemKind::Line },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
