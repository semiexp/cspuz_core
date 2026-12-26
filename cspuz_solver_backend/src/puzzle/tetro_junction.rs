use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::check_uniqueness;
use cspuz_rs_puzzles::puzzles::tetro_junction::{self, TetroJunctionArrow};

pub fn solve(url: &str) -> Result<Board, &'static str> {
    let problem = tetro_junction::deserialize_problem(url).ok_or("invalid url")?;
    let height = problem.len();
    let width = problem.first().ok_or("invalid url")?.len();
    if width == 0 {
        return Err("invalid url");
    }
    let ans = tetro_junction::solve_tetro_junction(&problem);
    let mut board = Board::new(
        BoardKind::ColoredGrid("#cccccc"),
        height,
        width,
        check_uniqueness(&ans),
    );

    for y in 0..height {
        for x in 0..width {
            if let Some((arrow, n)) = problem[y][x] {
                let arrow = match arrow {
                    TetroJunctionArrow::UpLeft => ItemKind::ArrowUpLeft,
                    TetroJunctionArrow::UpRight => ItemKind::ArrowUpRight,
                    TetroJunctionArrow::DownLeft => ItemKind::ArrowDownLeft,
                    TetroJunctionArrow::DownRight => ItemKind::ArrowDownRight,
                };
                board.push(Item::cell(y, x, "#cccccc", arrow));
                board.push(Item::cell(y, x, "black", ItemKind::Num(n)));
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

    const URL: &str = "https://opt-pan.github.io/penpa-edit/#m=edit&p=7VZBT/NGEL3nV1R7nsN6bUPsG1DgwgdtoULIiiInGIhwYurY5ZOj/HdmZtdNHHsNKYheqsirlzezs7Nj7+xb/lXGeQI+eOAOQYKDP6WG4ASID31+pPndzIo0CX+Bo7J4ynIEAFdnZ/AQp8tkEBmv0WBVBWF1BNV5GAklgB9HjKD6PVxVP8LqEqprNAlwkLtA5AhQCE838JbthE406UjElwYjvEMY53n2Oj4en2vqtzCqbkDQQsc8naCYZ38nQs/j/9NsPpkRMYkL3M3yafZiLMvyPnsuja8zWkN1xPmaKR1Ju5ukCeqkCXUkTXv5fNLJ/WOyLCddGQej9RpL/wfmPA4jSv/PDRxu4HW4wvEyXAnl1JvV70e4igh8Xf8Qw12PgAhZExjI4XB3dTgFOzvUQQ/aNIUetmlaYNcbFzjjZRSPN7gRqFwef+VR8ujzeME+pzze8njCo8fjAfscUin2Ktb2TvdNRygJCvflSRC+BB/rRFDhiXMNdEF5GroOUMUIeofgYZUYBuBL4xAYVu9SDF0IcIKLL8RxwXEwDuIAT67U0JFIGxx4EPiGDdAZY/JEPPXKYIm45glLHTygIAYqCDBxdlDI1phWrzOhIAZLD7H2GfoQUCLvvpoIS0adiH64EzsaDSJsOGKZpeNlmT/EUzw33I/wdCC3KOeTJBdhkZeGSbPsJZ0tmm6zx0WWJ50mIunUdfhPsvyegm8ZXuM0bRC6vTao6Syfpk2qyPF0b/3nr7/BzOPiqUFsta9GpGRRNBMo4maK8XO8s9p8s+f1QPwU/OBJVgegsMD/t/P/rJ3Ti5Df1qe+pm1G1TV+NlBdgXgpx/F4mqUCVQHY+VNsDNzEbEbsN1iRbmPg9MzsNfaG1Z3KFpYboM2IW7HP5P775TM/ke2/K98FtgG+1Cwz66vIMlffgrZV9dVli2xuM1tWfKnajHzN7l1gnKlv5S7jHcnmD/LvhPuQmUugr25Lrlo22IwsJKxvTesAWxFYeVjfi9YNfWbUD/ZPv8/a9wXXGqTve0Ep0rflHrMRL/udu2/vyHyNZ3mnBEK6VkFNtlPuGL6leJBvaRtasC1vkO1QOMjuihyk2joHyZbUQc6idijqruChrHY1Dy3Vkj201LbyiUaDNw==";

    #[test]
    #[rustfmt::skip]
    fn test_solve() {
        compare_board_and_check_no_solution_case!(
            solve(URL),
            Board {
                kind: BoardKind::ColoredGrid("#cccccc"),
                height: 4,
                width: 5,
                data: vec![
                    Item { y: 1, x: 3, color: "#cccccc", kind: ItemKind::ArrowUpLeft },
                    Item { y: 1, x: 3, color: "black", kind: ItemKind::Num(1) },
                    Item { y: 3, x: 7, color: "#cccccc", kind: ItemKind::ArrowDownRight },
                    Item { y: 3, x: 7, color: "black", kind: ItemKind::Num(2) },
                    Item { y: 5, x: 1, color: "#cccccc", kind: ItemKind::ArrowDownLeft },
                    Item { y: 5, x: 1, color: "black", kind: ItemKind::Num(1) },
                    Item { y: 5, x: 3, color: "#cccccc", kind: ItemKind::ArrowDownRight },
                    Item { y: 5, x: 3, color: "black", kind: ItemKind::Num(0) },
                    Item { y: 2, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 1, x: 2, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 3, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 4, color: "green", kind: ItemKind::Cross },
                    Item { y: 2, x: 5, color: "green", kind: ItemKind::Cross },
                    Item { y: 1, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 7, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 8, color: "green", kind: ItemKind::Cross },
                    Item { y: 2, x: 9, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 1, color: "green", kind: ItemKind::Cross },
                    Item { y: 3, x: 2, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 3, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 5, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 6, color: "green", kind: ItemKind::Cross },
                    Item { y: 4, x: 7, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 8, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 9, color: "green", kind: ItemKind::Cross },
                    Item { y: 6, x: 1, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 2, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 3, color: "green", kind: ItemKind::Cross },
                    Item { y: 5, x: 4, color: "green", kind: ItemKind::Cross },
                    Item { y: 6, x: 5, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 6, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 7, color: "green", kind: ItemKind::Cross },
                    Item { y: 5, x: 8, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 9, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 2, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 4, color: "green", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 6, color: "green", kind: ItemKind::Cross },
                    Item { y: 7, x: 8, color: "green", kind: ItemKind::Cross },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
