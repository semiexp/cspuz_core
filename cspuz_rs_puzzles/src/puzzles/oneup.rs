use crate::penpa_editor::{decode_penpa_editor_url, Item, PenpaEditorPuzzle};
use cspuz_rs::graph;
use cspuz_rs::solver::{IntVarArray1D, Solver};

pub fn solve_oneup(
    borders: &graph::InnerGridEdges<Vec<Vec<bool>>>,
) -> Option<Vec<Vec<Option<i32>>>> {
    let (h, w) = borders.base_shape();
    let mut solver = Solver::new();
    let num = &solver.int_var_2d((h, w), 1, h.min(w) as i32);
    solver.add_answer_key_int(num);

    let mut add_run = |cells: IntVarArray1D| {
        for n in 1..=cells.len() as i32 {
            solver.add_expr(cells.eq(n).any());
        }
        solver.all_different(cells);
    };

    for y in 0..h {
        let mut start = 0;
        for end in 1..=w {
            if end == w || borders.vertical[y][end - 1] {
                add_run(num.slice_fixed_y((y, start..end)));
                start = end;
            }
        }
    }
    for x in 0..w {
        let mut start = 0;
        for end in 1..=h {
            if end == h || borders.horizontal[end - 1][x] {
                add_run(num.slice_fixed_x((start..end, x)));
                start = end;
            }
        }
    }

    solver.irrefutable_facts().map(|f| f.get(num))
}

type Problem = graph::InnerGridEdges<Vec<Vec<bool>>>;

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    let PenpaEditorPuzzle::Square(grid) = decode_penpa_editor_url(url).ok()? else {
        return None;
    };
    let (h, w) = (grid.height(), grid.width());
    if h == 0 || w == 0 {
        return None;
    }

    let bold_line = Item::Line(2);
    let mut horizontal = vec![vec![false; w]; h - 1];
    for y in 1..h {
        for x in 0..w {
            horizontal[y - 1][x] = grid.get_horizontal_edge(y, x).contains(&bold_line);
        }
    }
    let mut vertical = vec![vec![false; w - 1]; h];
    for y in 0..h {
        for x in 1..w {
            vertical[y][x - 1] = grid.get_vertical_edge(y, x).contains(&bold_line);
        }
    }
    Some(graph::InnerGridEdges {
        horizontal,
        vertical,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/180798
        let borders = graph::InnerGridEdges {
            horizontal: crate::util::tests::to_bool_2d([
                [0, 0, 0, 0, 1],
                [0, 0, 1, 0, 0],
                [0, 0, 0, 1, 0],
                [0, 1, 0, 0, 0],
            ]),
            vertical: crate::util::tests::to_bool_2d([
                [0, 1, 0, 0],
                [0, 0, 1, 0],
                [1, 0, 0, 0],
                [0, 0, 0, 1],
                [0, 0, 0, 0],
            ]),
        };
        borders
    }

    #[test]
    fn test_oneup_problem() {
        let borders = problem_for_tests();
        let ans = solve_oneup(&borders);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = crate::util::tests::to_option_2d([
            [2, 1, 2, 3, 1],
            [3, 2, 1, 1, 2],
            [1, 4, 1, 2, 3],
            [4, 3, 2, 1, 1],
            [5, 1, 3, 2, 4],
        ]);
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_oneup_serializer() {
        let url = "https://opt-pan.github.io/penpa-edit/#m=solve&p=vVRdb9owFH3Pr5j87IfYQAd+Y13ZS8e+mKoqipCBtEQNuHOStTKiv733XoeBSabtZZPJ0eHY+H7kHsoftbYZH8DqDXnMBSwph/T0Y/wc1iyviky94eO6WhsLhPNPkwm/00WZRUlzKo0SJhhnEh7B0hc3fSFBptHOfVU7N1dJuufu+5EOj/Sb2gFOCQXhLeGEUBLO4Ch3PcL3hDHhgPCazlypHRMCihEjpiRnox4XsSQqYuDiwPugDzwXUPlBl8DlgQ+B+2tA46IngEOMG4p0SdgnvKAM3mIpUZRI30tcg79j0DvoEitNMS9re6eXGVPUXU7att4sMstUZetGKYx5LPJteCy/3xqbdW6hmK3uu84vjF3h5ScbT7ooAsGPSiAtc7ssQqmyefBdW2ueAmWjq3UgLHQFo1Wu88fwpmxbhQlUOkxRP+izaJtjzfuIPTN6EsnlBZfQ4J0bKTfm7oMKxpS7LzCEH5W7whlMGIOXgbPUjC4O1C96Q/vILr0oYuDThgO9Ber7Mr/2ymeVuBlnGOcd/Rop25ifkKrPA78vzWYBxSTspB1+p6xX5qFuzgo0ytinO+1It3dMF6lPF1lHuljFP053lO79i4j/8x/AHy363HjN2E67gXxwXKh2WqvRW+4CveUjDNi2EqgdbgL13FAgtT0FYstWoP3GWXjrubkwq3N/YaiWxTDUqcuSNHoF&a=RY7LCQAhDAV78ZyD5uOutYj9t7Emc1gIDJP3Iu595J+mXbRJ0yEjoZiJJZzlKjOaRtMUGMsXW+IX3st8VOZa5/6QvdiqLGgGb8aUSDwYzaA5+z3PP58P";
        let problem = deserialize_problem(url).unwrap();
        assert_eq!(problem, problem_for_tests());
    }
}
