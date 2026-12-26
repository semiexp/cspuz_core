use crate::board::{Board, BoardKind, Item, ItemKind};
use crate::uniqueness::Uniqueness;
use cspuz_rs_puzzles::puzzles::yoshi;

pub fn enumerate(url: &str, num_max_answers: usize) -> Result<(Board, Vec<Board>), &'static str> {
    let (clues, counts) = yoshi::deserialize_problem(url).ok_or("invalid url")?;
    let answers = yoshi::enumerate_answers_yoshi(&clues, &counts, num_max_answers);
    let uniqueness = match answers.len() {
        0 if num_max_answers > 0 => Uniqueness::NoAnswer,
        1 if num_max_answers > 1 => Uniqueness::Unique,
        2.. => Uniqueness::NonUnique,
        _ => Uniqueness::NotApplicable,
    };

    let height = clues.len();
    let width = clues[0].len();
    let mut common = Board::new(BoardKind::Empty, height, width + 4, uniqueness);
    common.add_grid(0, 0, height, width);
    for y in 0..height {
        for x in 0..width {
            if clues[y][x] {
                common.push(Item::cell(y, x, "#cccccc", ItemKind::Fill));
            }
        }
    }
    for (i, name) in ["I", "T", "L", "J", "S", "Z", "O"].into_iter().enumerate() {
        common.push(Item::cell(
            2 * i + 1,
            width + 1,
            "black",
            ItemKind::Text(name),
        ));
        common.push(Item::cell(
            2 * i + 1,
            width + 3,
            "black",
            ItemKind::TextString(format!("×{}", counts[i])),
        ));
    }

    let boards = answers
        .into_iter()
        .map(|answer| {
            let mut board = Board::new(
                BoardKind::Empty,
                height,
                width + 4,
                Uniqueness::NotApplicable,
            );
            for y in 0..height {
                for x in 0..width {
                    if answer[y][x] > 0 {
                        board.push(Item::cell(y, x, "green", ItemKind::Num(answer[y][x])));
                    }
                }
            }
            board
        })
        .collect();
    Ok((common, boards))
}

#[cfg(test)]
mod tests {
    use super::*;

    // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/155730
    const URL: &str = "https://opt-pan.github.io/penpa-edit/#m=solve&p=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&a=Rc7BCYUhDAPgXTznYGN96izi/mvoawM/BL5LINn74EuhTbSC50pZpYEhZZMOD7v8yZF6zZ4bLGTap1zp4Nv5nzgX";

    #[test]
    fn example_url_dispatch_and_rendering() {
        let url = format!("yoshi!{}", URL.trim());
        let (common, answers) = crate::decode_and_enumerate(url.as_bytes(), 10).unwrap();
        assert_eq!((common.height, common.width), (14, 14));
        assert!(!answers.is_empty());
        let initial_rows = ["####...###", "####..####", ".#########"];
        let mut expected_fills = vec![];
        for (y, row) in initial_rows.iter().enumerate() {
            for (x, cell) in row.chars().enumerate() {
                if cell == '#' {
                    expected_fills.push(Item::cell(y + 11, x, "#cccccc", ItemKind::Fill));
                }
            }
        }
        assert_eq!(
            common
                .data
                .iter()
                .filter(|item| item.kind == ItemKind::Fill)
                .cloned()
                .collect::<Vec<_>>(),
            expected_fills
        );
        for (i, count) in [1, 1, 1, 0, 1, 0, 0].into_iter().enumerate() {
            assert!(common.data.contains(&Item::cell(
                2 * i + 1,
                13,
                "black",
                ItemKind::TextString(format!("×{}", count)),
            )));
        }
        for answer in answers {
            assert_eq!((answer.height, answer.width), (14, 14));
            assert_eq!(answer.data.len(), 16);
            for step in 1..=4 {
                assert_eq!(
                    answer
                        .data
                        .iter()
                        .filter(|item| item.kind == ItemKind::Num(step))
                        .count(),
                    4
                );
            }
            for item in answer.data {
                assert_eq!(item.color, "green");
                assert!(item.x < 20);
                assert!(!expected_fills
                    .iter()
                    .any(|clue| (clue.y, clue.x) == (item.y, item.x)));
            }
        }
    }

    // A minimal predecoded version of the same template, also accepted by WASM.
    fn predecoded_url(rows: &[&str], counts: [i32; 7]) -> String {
        let mut fills = vec![];
        for (y, row) in rows.iter().enumerate() {
            for (x, cell) in row.chars().enumerate() {
                if cell == '#' {
                    fills.push(format!("\"{}\":8", 38 + 18 * (14 - rows.len() + y) + x));
                }
            }
        }
        let numbers = counts
            .into_iter()
            .enumerate()
            .map(|(i, n)| format!("\"{}\":[\"x{}\",1,\"10\"]", 69 + 36 * i, n))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "yoshi!penpa-edit-predecoded:square,14,14\n[]\n[]\n{{\"zS\":{{{}}},\"zN\":{{{}}},\"zY\":{{}}}}",
            fills.join(","), numbers,
        )
    }

    #[test]
    fn predecoded_dispatch_limits_and_uniqueness() {
        let url = predecoded_url(
            &["######....", "######..##", "######..##"],
            [1, 0, 0, 0, 0, 0, 1],
        );
        let (common, answers) = crate::decode_and_enumerate(url.as_bytes(), 10).unwrap();
        assert_eq!(common.uniqueness, Uniqueness::NonUnique);
        let mut expected = vec![];
        for (i, o) in [(1, 2), (2, 1)] {
            let mut board = Board::new(BoardKind::Empty, 14, 14, Uniqueness::NotApplicable);
            for x in 6..10 {
                board.push(Item::cell(11, x, "green", ItemKind::Num(i)));
            }
            for y in 12..14 {
                for x in 6..8 {
                    board.push(Item::cell(y, x, "green", ItemKind::Num(o)));
                }
            }
            expected.push(board);
        }
        assert_eq!(answers, expected);
        let (common, limited) = crate::decode_and_enumerate(url.as_bytes(), 1).unwrap();
        assert_eq!(limited, expected[..1]);
        assert_eq!(common.uniqueness, Uniqueness::NotApplicable);
        let (common, answers) = crate::decode_and_enumerate(url.as_bytes(), 0).unwrap();
        assert!(answers.is_empty());
        assert_eq!(common.uniqueness, Uniqueness::NotApplicable);
    }

    #[test]
    fn unique_and_unsatisfiable() {
        let url = predecoded_url(&["######...."], [1, 0, 0, 0, 0, 0, 0]);
        let (common, answers) = crate::decode_and_enumerate(url.as_bytes(), 2).unwrap();
        assert_eq!(common.uniqueness, Uniqueness::Unique);
        assert_eq!(answers.len(), 1);
        let url = predecoded_url(&["######...."], [0; 7]);
        let (common, answers) = crate::decode_and_enumerate(url.as_bytes(), 2).unwrap();
        assert_eq!(common.uniqueness, Uniqueness::NoAnswer);
        assert!(answers.is_empty());
    }

    #[test]
    fn registration_and_invalid_urls() {
        assert!(crate::list_puzzles_for_enumerate().contains(&(
            "Yoshi's Tetris".to_string(),
            "ヨッシーのテトリス".to_string()
        )));
        assert!(crate::list_penpa_edit_puzzles()
            .iter()
            .any(|p| p.0 == "yoshi"));
        assert!(!crate::list_puzzles_for_solve()
            .iter()
            .any(|p| p.0 == "Yoshi's Tetris"));
        assert_eq!(
            crate::decode_and_enumerate(b"yoshi!penpa-edit-predecoded:invalid", 2),
            Err("invalid url")
        );
        let url = predecoded_url(&[], [0; 7]).replacen("yoshi!", "unknown!", 1);
        assert_eq!(
            crate::decode_and_enumerate(url.as_bytes(), 2),
            Err("unknown puzzle type")
        );
    }
}
