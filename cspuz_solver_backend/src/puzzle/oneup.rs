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
            solve("https://opt-pan.github.io/penpa-edit/#m=solve&p=vVRbT+pMFH3nV5h5dRI7LXjKJD5w08Qoigc/jjaEDKXY6tDRXpSU6G93z0xJL6DHl+9k6M7q2pt9a1fjl5RFHm7BsWxsYALHNG11NQ35255xkHCPHlyF3kH6jDtp4ouIHmCMr05P8ZLx2MPnd4/d/lPnbdD5c9S6t6zb4fLwsT+6fVxM/iMjIziKjCG3w8vrfpcfnmX3l37n1Rt4x9excH3usQXL7ifnax6e2g/+kvTO/Z69ZKERv9jj9mt3dHLScPJ2pg0HEYSRCRdB049s+KEIE6MbNG1sshu6yWbUmb7j7LaAdgF/0w3YobJE2Ttlx+DGmaVsX1lD2ZayFypmQDeIENgWIYhCSUJMTMwtbgO2NTaBt3LeAGxYOQ8xllHCOr5tQYhZpCR5uNEssExp5pjYwLfzGGjHKJVSrUGvE9VxT9mmssdqkl9yDY2GY+qHLk/rZwh2DxtGseCzOI2WzPVm3pq5CaL6NSh7KlyYruZehGgSpTnDhXjmQbgvwdZVIYOHUETeXpckvcXDV6mka0+quYgWsqWS441xXh1FaaRCuUHk8iqVREHlnkWReKswK5b4FWLOEtBU7AfP1UxeWNtlwqotsidWq7Yq1vHeQGukLscCPTSlGto06+DsjFZEg7MRyOGSZgOpBgcheLQYrVKeBK7gAkrmHLz1WlwABwWcKL9EPU0SA/AwxwDvAOpNzS40c02dbIyRrN1V/5YQrcQrNK97k/euWM1hPAeVFoQtcMTpQjyleSiRKu7oCYY/nACSbCeQUE8g0Z4J9Kfk/56iPX3XD8z4Bx+tv34O1rmuRfSNtAtnnd4KvMp+I/KSdx//hZ5L3jq/I17Z7K5+gd0jYWDrKgZqV8hA7mgZuC/kLLPWFS27qotaltrRtSxVlrYzbXwC&a=RY7LCQAhDAV78ZyD5uNqLWL/bUgyh4XAY14m4jlX/mnaZTRpOkQzFDLIxTJ2kWEapmGaEYvA9F53Pqp0pfygxW4XRa9dYMaEMIM3Y9fBTDP/fB8="),
            Board {
                kind: BoardKind::Grid,
                height: 5,
                width: 5,
                data: vec![
                    Item { y: 2, x: 1, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 2, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 3, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 4, x: 7, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 3, x: 8, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 1, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 5, x: 6, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 6, x: 9, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 2, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 8, x: 5, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 7, x: 8, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 9, x: 4, color: "black", kind: ItemKind::BoldWall },
                    Item { y: 1, x: 1, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 1, x: 3, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 1, x: 5, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 1, x: 7, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 1, x: 9, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 3, x: 1, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 3, x: 3, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 3, x: 5, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 3, x: 7, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 3, x: 9, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 5, x: 1, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 5, x: 3, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 5, x: 5, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 5, x: 7, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 5, x: 9, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 7, x: 1, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 7, x: 3, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 7, x: 5, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 7, x: 7, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 7, x: 9, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 9, x: 1, color: "green", kind: ItemKind::Num(2) },
                    Item { y: 9, x: 3, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 9, x: 5, color: "green", kind: ItemKind::Num(1) },
                    Item { y: 9, x: 7, color: "green", kind: ItemKind::Num(3) },
                    Item { y: 9, x: 9, color: "green", kind: ItemKind::Num(2) },
                ],
                uniqueness: Uniqueness::Unique,
            },
        );
    }
}
