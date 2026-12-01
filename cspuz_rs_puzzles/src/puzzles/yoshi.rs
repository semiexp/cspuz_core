use crate::penpa_editor::{decode_penpa_editor_url, Item, PenpaEditorPuzzle};

type Tetromino = [(usize, usize); 4];

fn tetromino_rotations() -> Vec<Vec<Tetromino>> {
    // I, T, L, J, S, Z, O, in the order of the problem's diagrams.
    let pieces = [
        [(0, 0), (0, 1), (0, 2), (0, 3)],
        [(0, 0), (0, 1), (0, 2), (1, 1)],
        [(0, 0), (0, 1), (0, 2), (1, 0)],
        [(0, 0), (0, 1), (0, 2), (1, 2)],
        [(0, 1), (0, 2), (1, 0), (1, 1)],
        [(0, 0), (0, 1), (1, 1), (1, 2)],
        [(0, 0), (0, 1), (1, 0), (1, 1)],
    ];
    pieces
        .into_iter()
        .map(|mut piece| {
            let mut rotations = vec![];
            for _ in 0..4 {
                piece.sort_unstable();
                if !rotations.contains(&piece) {
                    rotations.push(piece);
                }
                let height = piece.iter().map(|&(y, _)| y).max().unwrap() + 1;
                piece = piece.map(|(y, x)| (x, height - 1 - y));
            }
            rotations
        })
        .collect()
}

/// Enumerates Yoshi's Tetris answers, using only rotations (no reflections).
///
/// `counts` gives the number of I, T, L, J, S, Z, O tetrominoes, respectively,
/// with L/J and S/Z ordered as in the problem's diagrams. Each answer uses the
/// original board coordinates and 1-based drop numbers. Initial minos and cells
/// that receive no tetromino are represented by 0.
///
/// Cleared rows are removed from the playable rows: placing a mino above those
/// rows would have no corresponding cell in the original answer grid.
/// Invalid inputs (an empty or ragged board, or other than seven nonnegative
/// counts) produce no answers.
pub fn enumerate_answers_yoshi(
    clues: &[Vec<bool>],
    counts: &[i32],
    num_max_answers: usize,
) -> Vec<Vec<Vec<i32>>> {
    if num_max_answers == 0
        || clues.is_empty()
        || clues[0].is_empty()
        || clues.iter().any(|row| row.len() != clues[0].len())
        || counts.len() != 7
        || counts.iter().any(|&n| n < 0)
    {
        return vec![];
    }
    let height = clues.len();
    let width = clues[0].len();
    let num_pieces = counts.iter().map(|&n| n as u64).sum::<u64>();
    if num_pieces > height as u64 || num_pieces > i32::MAX as u64 {
        return vec![];
    }
    let num_pieces = num_pieces as usize;
    let num_minos = clues.iter().flatten().filter(|&&cell| cell).count();
    // Every piece clears at least one row, and all minos must eventually vanish.
    if (num_minos + 4 * num_pieces) % width != 0
        || (num_minos + 4 * num_pieces) / width < num_pieces
    {
        return vec![];
    }

    let mut search = Search {
        clues,
        rotations: tetromino_rotations(),
        counts: counts.to_vec(),
        answer: vec![vec![0; width]; height],
        answers: vec![],
        num_max_answers,
    };
    search.dfs(&(0..height).collect::<Vec<_>>(), num_pieces, 1);
    search.answers
}

struct Search<'a> {
    clues: &'a [Vec<bool>],
    rotations: Vec<Vec<Tetromino>>,
    counts: Vec<i32>,
    answer: Vec<Vec<i32>>,
    answers: Vec<Vec<Vec<i32>>>,
    num_max_answers: usize,
}

impl Search<'_> {
    fn occupied(&self, y: usize, x: usize) -> bool {
        self.clues[y][x] || self.answer[y][x] != 0
    }

    // `rows` maps the current board's rows to the original answer coordinates.
    fn dfs(&mut self, rows: &[usize], remaining: usize, step: usize) {
        let height = rows.len();
        let width = self.clues[0].len();
        let mut tops = vec![height; width];
        let mut num_minos = 0;
        let mut occupied_rows = 0;
        for (y, &original_y) in rows.iter().enumerate() {
            let mut row_minos = 0;
            for x in 0..width {
                if self.occupied(original_y, x) {
                    tops[x] = tops[x].min(y);
                    row_minos += 1;
                }
            }
            num_minos += row_minos;
            occupied_rows += usize::from(row_minos > 0);
        }
        if remaining == 0 {
            if num_minos == 0 {
                self.answers.push(self.answer.clone());
            }
            return;
        }
        // Every row containing a mino must be filled. Empty rows may remain
        // unused, but there must also be space for all remaining tetrominoes.
        if occupied_rows * width - num_minos > 4 * remaining
            || height < remaining
            || height * width - num_minos < 4 * remaining
        {
            return;
        }

        for kind in 0..7 {
            if self.counts[kind] == 0 {
                continue;
            }
            for rotation in 0..self.rotations[kind].len() {
                let piece = self.rotations[kind][rotation];
                let piece_width = piece.iter().map(|&(_, x)| x).max().unwrap() + 1;
                if piece_width > width {
                    continue;
                }
                for left in 0..=width - piece_width {
                    // The first obstacle in each column limits the vertical
                    // translation. A piece cannot pass through an overhang.
                    let mut top = height;
                    let mut fits = true;
                    for &(dy, dx) in &piece {
                        if tops[left + dx] <= dy {
                            fits = false;
                            break;
                        }
                        top = top.min(tops[left + dx] - dy - 1);
                    }
                    if !fits {
                        continue;
                    }
                    for &(dy, dx) in &piece {
                        self.answer[rows[top + dy]][left + dx] = step as i32;
                    }
                    // Removing all full rows at once also handles simultaneous
                    // clears and preserves the original coordinates of survivors.
                    let next_rows = rows
                        .iter()
                        .copied()
                        .filter(|&y| !(0..width).all(|x| self.occupied(y, x)))
                        .collect::<Vec<_>>();
                    if next_rows.len() < height {
                        self.counts[kind] -= 1;
                        self.dfs(&next_rows, remaining - 1, step + 1);
                        self.counts[kind] += 1;
                    }
                    for &(dy, dx) in &piece {
                        self.answer[rows[top + dy]][left + dx] = 0;
                    }
                    if self.answers.len() >= self.num_max_answers {
                        return;
                    }
                }
            }
        }
    }
}

type Problem = (Vec<Vec<bool>>, Vec<i32>);

/// Reads the fixed 14-by-14 Penpa template: the left ten columns are the
/// playfield, and column 13 contains `xN` at rows 1, 3, ..., 13 for I/T/L/J/S/Z/O.
/// Coordinates are zero-based. Empty rows above the initial minos are retained.
pub fn deserialize_problem(url: &str) -> Option<Problem> {
    let decoded = match decode_penpa_editor_url(url).ok()? {
        PenpaEditorPuzzle::Square(square) => square,
        _ => return None,
    };
    if decoded.height() != 14 || decoded.width() != 14 {
        return None;
    }

    let mut clues = vec![vec![false; 10]; 14];
    for y in 0..14 {
        for x in 0..10 {
            clues[y][x] = decoded
                .get_cell(y, x)
                .iter()
                .any(|item| matches!(item, Item::Fill(_)));
        }
    }
    let mut counts = vec![];
    for kind in 0..7 {
        let mut count = None;
        for item in decoded.get_cell(2 * kind + 1, 13) {
            if let Item::Text(text) = item {
                let n = text.text.strip_prefix('x')?.parse::<i32>().ok()?;
                if n < 0 || count.replace(n).is_some() {
                    return None;
                }
            }
        }
        counts.push(count?);
    }
    Some((clues, counts))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(rows: &[&str]) -> Vec<Vec<bool>> {
        rows.iter()
            .map(|row| row.chars().map(|c| c == '#').collect())
            .collect()
    }

    #[test]
    fn rotations_do_not_reflect_or_duplicate() {
        let rotations = tetromino_rotations();
        assert_eq!(
            rotations.iter().map(Vec::len).collect::<Vec<_>>(),
            vec![2, 4, 4, 4, 2, 2, 1]
        );
        for (a, b) in [(2, 3), (4, 5)] {
            assert!(rotations[a].iter().all(|p| !rotations[b].contains(p)));
        }
    }

    #[test]
    fn horizontal_and_vertical_i() {
        let counts = [1, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            enumerate_answers_yoshi(&board(&["...."]), &counts, 10),
            vec![vec![vec![1, 1, 1, 1]]]
        );
        assert_eq!(
            enumerate_answers_yoshi(&board(&[".#", ".#", ".#", ".#"]), &counts, 10),
            vec![vec![vec![1, 0]; 4]]
        );
    }

    #[test]
    fn handedness_and_rotations() {
        for (clues, kind) in [
            (board(&["...", ".##"]), 2),
            (board(&["...", "##."]), 3),
            (board(&["..", "#.", "#."]), 2),
            (board(&["..", ".#", ".#"]), 3),
        ] {
            let mut counts = [0; 7];
            counts[kind] = 1;
            let expected = clues
                .iter()
                .map(|row| row.iter().map(|&c| i32::from(!c)).collect::<Vec<_>>())
                .collect::<Vec<_>>();
            assert_eq!(enumerate_answers_yoshi(&clues, &counts, 10), vec![expected]);
            counts.swap(2, 3);
            assert!(enumerate_answers_yoshi(&clues, &counts, 10).is_empty());
        }
    }

    #[test]
    fn original_coordinates() {
        let clues = board(&["..##", "....", "..##", "...."]);
        let counts = [0, 0, 0, 0, 0, 0, 3];
        // The final O occupies adjacent current rows, originally rows 1 and 3.
        let expected = vec![vec![
            vec![2, 2, 0, 0],
            vec![2, 2, 3, 3],
            vec![1, 1, 0, 0],
            vec![1, 1, 3, 3],
        ]];
        assert_eq!(enumerate_answers_yoshi(&clues, &counts, 10), expected);
    }

    #[test]
    fn pieces_can_be_dropped_in_any_order_and_answer_limit() {
        let clues = board(&["....", "..##", "..##"]);
        let counts = [1, 0, 0, 0, 0, 0, 1];
        let expected = vec![
            vec![vec![1, 1, 1, 1], vec![2, 2, 0, 0], vec![2, 2, 0, 0]],
            vec![vec![2, 2, 2, 2], vec![1, 1, 0, 0], vec![1, 1, 0, 0]],
        ];
        assert_eq!(enumerate_answers_yoshi(&clues, &counts, 10), expected);
        assert_eq!(enumerate_answers_yoshi(&clues, &counts, 1), expected[..1]);
        assert!(enumerate_answers_yoshi(&clues, &counts, 0).is_empty());
    }

    #[test]
    fn cannot_pass_through_an_overhang() {
        // The holes match a rotated J, but the top row blocks its descent.
        let clues = board(&[".##", "..."]);
        assert!(enumerate_answers_yoshi(&clues, &[0, 0, 0, 1, 0, 0, 0], 10).is_empty());
    }

    #[test]
    fn every_drop_must_clear_a_row() {
        // Two O pieces could tile this board, but the first clears no row.
        assert!(
            enumerate_answers_yoshi(&board(&["....", "...."]), &[0, 0, 0, 0, 0, 0, 2], 10)
                .is_empty()
        );
    }

    #[test]
    fn all_pieces_and_minos_must_be_used() {
        assert!(enumerate_answers_yoshi(&board(&["...."]), &[2, 0, 0, 0, 0, 0, 0], 10).is_empty());
        assert!(enumerate_answers_yoshi(&board(&["#..."]), &[0; 7], 10).is_empty());
        assert!(enumerate_answers_yoshi(&board(&["####"]), &[0; 7], 10).is_empty());
        assert_eq!(
            enumerate_answers_yoshi(&board(&["...."]), &[0; 7], 10),
            vec![vec![vec![0; 4]]]
        );
        // The empty top row need not be used.
        assert_eq!(
            enumerate_answers_yoshi(&board(&["....", "...."]), &[1, 0, 0, 0, 0, 0, 0], 10),
            vec![vec![vec![0; 4], vec![1; 4]]]
        );
        // Four occupied rows have twelve holes, requiring at least three pieces.
        assert!(enumerate_answers_yoshi(
            &board(&["#...", "#...", "#...", "#..."]),
            &[1, 0, 0, 0, 0, 0, 0],
            10
        )
        .is_empty());
    }

    #[test]
    fn invalid_inputs() {
        assert!(enumerate_answers_yoshi(&[], &[0; 7], 10).is_empty());
        assert!(enumerate_answers_yoshi(&[vec![]], &[0; 7], 10).is_empty());
        assert!(enumerate_answers_yoshi(&[vec![false], vec![]], &[0; 7], 10).is_empty());
        assert!(enumerate_answers_yoshi(&board(&["...."]), &[1], 10).is_empty());
        assert!(enumerate_answers_yoshi(&board(&["...."]), &[-1, 0, 0, 0, 0, 0, 0], 10).is_empty());
        assert!(enumerate_answers_yoshi(&board(&["...."]), &[i32::MAX; 7], 10).is_empty());
    }

    #[test]
    fn deserialize_example_url() {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/155730
        let url = "https://opt-pan.github.io/penpa-edit/#m=solve&p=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&a=Rc7BCYUhDAPgXTznYGN96izi/mvoawM/BL5LINn74EuhTbSC50pZpYEhZZMOD7v8yZF6zZ4bLGTap1zp4Nv5nzgX";
        let (clues, counts) = deserialize_problem(url).unwrap();
        let mut expected = vec![vec![false; 10]; 11];
        expected.extend(board(&["####...###", "####..####", ".#########"]));
        assert_eq!(clues, expected);
        assert_eq!(counts, vec![1, 1, 1, 0, 1, 0, 0]);
        assert!(!enumerate_answers_yoshi(&clues, &counts, 2).is_empty());
    }

    fn predecoded_url(counts: &[&str]) -> String {
        let mut body = json::object! {"zS": {}, "zN": {}, "zY": {}};
        for (i, &count) in counts.iter().enumerate() {
            body["zN"][&format!("{}", 69 + 36 * i)] = json::array![count, 1, "10"];
        }
        // Sidebar decorations must not become playfield minos.
        body["zS"]["48"] = 8.into();
        format!(
            "penpa-edit-predecoded:square,14,14\n[]\n[]\n{}",
            body.dump()
        )
    }

    #[test]
    fn deserialize_predecoded_counts() {
        let url = predecoded_url(&["x0", "x2", "x3", "x4", "x5", "x6", "x7"]);
        assert_eq!(
            deserialize_problem(&url),
            Some((vec![vec![false; 10]; 14], vec![0, 2, 3, 4, 5, 6, 7]))
        );
    }

    #[test]
    fn deserialize_invalid_template() {
        let url = predecoded_url(&["x0"; 7]);
        assert!(deserialize_problem(&url.replace("square,14,14", "square,13,14")).is_none());
        assert!(deserialize_problem(&url.replace("square,14,14", "square,14,13")).is_none());
        assert!(deserialize_problem(&predecoded_url(&["x0"; 6])).is_none());
        for count in ["x-1", "1", "x", "x2147483648", "xabc"] {
            assert!(deserialize_problem(&predecoded_url(&[count; 7])).is_none());
        }
        assert!(deserialize_problem("penpa-edit-predecoded:invalid").is_none());
    }
}
