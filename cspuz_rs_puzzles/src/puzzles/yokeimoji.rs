use std::collections::BTreeMap;

use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_pzprxs, url_to_problem, Choice2, Combinator, Dict, Grid, HexInt, Map,
};
use cspuz_rs::solver::{count_true, Solver};

pub fn solve_yokeimoji(clues: &[Vec<char>]) -> Option<Vec<Vec<Option<bool>>>> {
    let (h, w) = util::infer_shape(clues);
    if w == 0 || clues.iter().any(|row| row.len() != w) {
        return None;
    }

    let mut solver = Solver::new();
    let is_black = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(is_black);

    solver.add_expr(is_black.any());
    solver.add_expr(!is_black.conv2d_and((1, 2)));
    solver.add_expr(!is_black.conv2d_and((2, 1)));
    graph::active_vertices_connected_2d(&mut solver, !is_black);

    let mut lines = vec![];
    for y in 0..h {
        lines.push((clues[y].clone(), is_black.slice_fixed_y((y, ..))));
    }
    for x in 0..w {
        let column = clues.iter().map(|row| row[x]).collect();
        lines.push((column, is_black.slice_fixed_x((.., x))));
    }

    let mut words = BTreeMap::<&[char], Vec<_>>::new();
    for (letters, black) in &lines {
        for i in 0..letters.len() - 1 {
            if !(letters[i] == 'ン' || letters[i] == 'ー') {
                for end in i + 2..=letters.len() {
                    words.entry(&letters[i..end]).or_default().push((black, i));
                }
                continue;
            }

            // A forbidden pair must be broken. Otherwise these two cells can
            // both be white only if the word already started before i.
            let forbidden = (letters[i] == 'ン'
                && (letters[i + 1] == 'ン' || letters[i + 1] == 'ー'))
                || (letters[i] == 'ー' && letters[i + 1] == 'ー');
            let broken = black.at(i) | black.at(i + 1);
            if forbidden || i == 0 {
                solver.add_expr(broken);
            } else {
                solver.add_expr(black.at(i - 1).imp(black.at(i + 1)));
            }
        }
    }

    for (word, candidates) in words {
        if candidates.len() < 2 {
            continue;
        }
        let mut occurrences = vec![];
        for (black, start) in candidates {
            // Count only maximal runs of white cells.
            let end = start + word.len();
            let mut present = !black.slice(start..end).any();
            if start > 0 {
                present = present & black.at(start - 1);
            }
            if end < black.len() {
                present = present & black.at(end);
            }
            occurrences.push(present);
        }
        solver.add_expr(count_true(occurrences).le(1));
    }

    solver.irrefutable_facts().map(|f| f.get(is_black))
}

type Problem = Vec<Vec<char>>;

fn combinator() -> impl Combinator<Problem> {
    // pzprxs reserves codes below 26 for consonants, including n for ン.
    const OFFSET: i32 = 'ア' as i32 - 26;
    const KANA: &str = "アイウエオカキクケコガギグゲゴサシスセソザジズゼゾタチツテトダヂヅデドナニヌネノハヒフヘホバビブベボパピプペポマミムメモヤユヨラリルレロワヰヱヲ";
    let letter = Map::new(
        HexInt,
        |c| match c {
            'ン' => Some(13),
            'b'..='z' if c != 'n' => Some(c as i32 - 'a' as i32),
            _ if KANA.contains(c) => Some(c as i32 - OFFSET),
            _ => None,
        },
        |n| match n {
            13 => Some('ン'),
            1..=25 => Some((b'a' + n as u8) as char),
            _ => {
                let c = char::from_u32((n + OFFSET) as u32)?;
                KANA.contains(c).then_some(c)
            }
        },
    );
    Grid::new(Choice2::new(Dict::new('ー', "."), letter))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let mut url = problem_to_url_pzprxs(combinator(), "yokeimoji", problem.clone())?;
    if url.ends_with('.') {
        url.push('/');
    }
    Some(url)
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    let problem = url_to_problem(combinator(), &["yokeimoji"], url)?;
    if problem.first()?.is_empty() {
        return None;
    }
    Some(problem)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/181586
        vec![
            vec!['ー', 'ア', 'イ', 'ン', 'ン'],
            vec!['ア', 'ア', 'ン', 'ア', 'ア'],
            vec!['ア', 'ー', 'ン', 'イ', 'ア'],
            vec!['ア', 'ン', 'ア', 'ア', 'ー'],
            vec!['ン', 'ー', 'ア', 'ン', 'ー'],
        ]
    }

    #[test]
    fn test_yokeimoji_problem() {
        let expected = util::tests::to_option_bool_2d([
            [1, 0, 0, 0, 1],
            [0, 0, 0, 1, 0],
            [0, 0, 1, 0, 0],
            [0, 0, 0, 0, 0],
            [0, 1, 0, 0, 1],
        ]);
        assert_eq!(solve_yokeimoji(&problem_for_tests()), Some(expected));
    }

    #[test]
    fn test_yokeimoji_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?yokeimoji/5/5/.-1a-1cdd-1a-1ad-1a-1a-1a.d-1c-1a-1ad-1a-1a.d.-1ad./";
        util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
