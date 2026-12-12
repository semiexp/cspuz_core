//! Redundant cut constraints for vertex-disjoint paths.
//!
//! Orient every path and assign unit flow to its edges. At grid corner (y,x),
//! H is the net downward flow between rows y-1 and y, in columns 0..x.
//! A path may cross the same cut in both directions. Only the *net* flow
//! matters. In particular, this does not require the paths to be monotone.
use std::collections::BTreeMap;

use cspuz_rs::graph::BoolGridEdges;
use cspuz_rs::solver::{BoolExpr, BoolVarArray1D, Solver, FALSE, TRUE};

type Point = (usize, usize);

pub(super) fn add_constraints(
    solver: &mut Solver,
    clues: &[Vec<Option<i32>>],
    lines: &BoolGridEdges,
) {
    let (h, w) = crate::util::infer_shape(clues);
    let mut ends = BTreeMap::<i32, Vec<Point>>::new();
    for y in 0..h {
        for x in 0..w {
            if let Some(id) = clues[y][x] {
                ends.entry(id).or_default().push((y, x));
            }
        }
    }
    // Never choose a pairing on behalf of the path constraint.
    if ends.is_empty() || ends.values().any(|p| p.len() != 2) {
        return;
    }

    // Reorienting paths changes H only by multiples of two. Share its
    // parity between the top-to-bottom and left-to-right projections.
    let parity = solver.bool_var_1d((h + 1) * (w + 1));
    let mut supply = vec![vec![0; w]; h];
    for p in ends.values() {
        let [(y1, x1), (y2, x2)] = [p[0], p[1]];
        supply[y1][x1] = 1;
        supply[y2][x2] = -1;
    }
    add_projection(solver, lines, &supply, &parity, true);
    let mut changed = false;
    for p in ends.values() {
        let [(y1, x1), (y2, x2)] = [p[0], p[1]];
        if x1 > x2 {
            supply[y1][x1] = -1;
            supply[y2][x2] = 1;
            changed = true;
        }
    }
    if changed {
        add_projection(solver, lines, &supply, &parity, false);
    }
}

// Each arc (i -> j, d) means H[j] >= H[i] + d. Propagate bounds before
// creating the order bits. A crossing of the bounds proves infeasibility.
fn tighten_bounds(arcs: &[Vec<(usize, i64)>], low: &mut [i64], high: &mut [i64]) -> bool {
    loop {
        let mut changed = false;
        for (i, neighbors) in arcs.iter().enumerate() {
            for &(j, d) in neighbors {
                if low[i] + d > high[j] {
                    return false;
                }
                if low[i] + d > low[j] {
                    low[j] = low[i] + d;
                    changed = true;
                }
                if high[j] - d < high[i] {
                    high[i] = high[j] - d;
                    changed = true;
                }
            }
        }
        if !changed {
            return true;
        }
    }
}

fn add_projection(
    solver: &mut Solver,
    lines: &BoolGridEdges,
    supply: &[Vec<i64>],
    parity: &BoolVarArray1D,
    encode_edge_parity: bool,
) {
    let (h, w) = crate::util::infer_shape(supply);
    let stride = w + 1;
    let n = (h + 1) * stride;
    let mut arcs = vec![vec![]; n];
    let mut links = vec![];
    let mut bound = |i: usize, j: usize, lo: i64, hi: i64| {
        arcs[i].push((j, lo));
        arcs[j].push((i, -hi));
    };
    let mut low = vec![-(w as i64); n];
    let mut high = vec![w as i64; n];
    let mut above = 0;
    for y in 0..=h {
        let mut left = 0;
        for x in 0..=w {
            let a = y * stride + x;
            if y == 0 || x == 0 || y == h || x == w {
                // Only the full-width prefix can have nonzero boundary flow.
                let value = if x == w { above } else { 0 };
                low[a] = value;
                high[a] = value;
            }
            if y == h || x == w {
                continue;
            }

            // Corners a,b,c,d in row-major order. Conservation on the
            // current row to the left gives H[c]-H[a] = left - R,
            // where R is the flow from the left neighbor into this cell.
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            if y > 0 {
                bound(a, b, -1, 1);
                links.push((a, b, 0, lines.vertical.at((y - 1, x))));
            }
            if x > 0 {
                bound(a, c, left - 1, left + 1);
                links.push((a, c, left, lines.horizontal.at((y, x - 1))));
            }

            // Each diagonal cuts two of the four incident edges. At an
            // ordinary vertex at most one enters and at most one leaves.
            // At an endpoint the net outward flow is either 0 or q.
            let q = supply[y][x];
            let (lo, hi) = if q == 0 {
                (-1, 1)
            } else {
                (q.min(0), q.max(0))
            };
            bound(a, d, left + lo, left + hi);
            bound(b, c, left + lo, left + hi);
            left += q;
        }
        above += left;
    }
    if !tighten_bounds(&arcs, &mut low, &mut high) {
        solver.add_expr(FALSE);
        return;
    }

    // On large, sparse boards the order encoding alone can take cubic
    // space. Skip this redundant projection if its bits would cost more
    // than 16 per corner on average. This is not a bound on any flow.
    let bit_count: i64 = (0..n).map(|i| high[i] - low[i]).sum();
    if bit_count > 16 * n as i64 {
        return;
    }

    let bits: Vec<_> = (0..n)
        .map(|i| solver.bool_var_1d((high[i] - low[i]) as usize))
        .collect();
    let ge = |i: usize, t: i64| -> BoolExpr {
        if t <= low[i] {
            TRUE
        } else if t > high[i] {
            FALSE
        } else {
            bits[i].at((t - low[i] - 1) as usize).expr()
        }
    };
    for i in 0..n {
        for t in low[i] + 1..=high[i] {
            if t > low[i] + 1 {
                solver.add_expr(ge(i, t).imp(ge(i, t - 1)));
            }
            for &(j, d) in &arcs[i] {
                if t + d > low[j] {
                    solver.add_expr(ge(i, t).imp(ge(j, t + d)));
                }
            }
        }
    }
    for i in 0..n {
        for t in low[i]..=high[i] {
            solver.add_expr(!ge(i, t) | ge(i, t + 1) | parity.at(i).iff(t % 2 != 0));
        }
    }
    for (i, j, offset, line) in links {
        // H[j]-H[i]-offset is 0 on an unused edge, +/-1 otherwise.
        if encode_edge_parity {
            // With odd offset a line joins equal parities, otherwise opposite.
            let same = parity.at(i).iff(parity.at(j));
            solver.add_expr(line.iff(same.iff(offset % 2 != 0)));
        }
        for t in low[i].min(low[j] - offset) + 1..=high[i].max(high[j] - offset) {
            solver.add_expr(&line | ge(i, t).iff(ge(j, t + offset)));
        }
    }
}
