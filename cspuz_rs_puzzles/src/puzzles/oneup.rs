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

pub fn deserialize_problem(_url: &str) -> Option<graph::InnerGridEdges<Vec<Vec<bool>>>> {
    todo!()
}
