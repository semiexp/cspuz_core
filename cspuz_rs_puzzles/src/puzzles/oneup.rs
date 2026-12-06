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

pub fn deserialize_problem(url: &str) -> Option<graph::InnerGridEdges<Vec<Vec<bool>>>> {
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
