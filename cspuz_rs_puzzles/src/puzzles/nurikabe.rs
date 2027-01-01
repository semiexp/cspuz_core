use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url, url_to_problem, Choice, Combinator, Dict, Grid, HexInt, Optionalize, Spaces,
};
use cspuz_rs::solver::{any, count_true, sum, BoolVarArray2D, Solver};

/// `Reachable` is the default encoding. `GroupId` is kept for tests and local A/B.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NurikabeModel {
    GroupId,
    Reachable,
}

const DEFAULT_MODEL: NurikabeModel = NurikabeModel::Reachable;

// The redundant constraints of the `Reachable` model are added only when their bound is tight
// enough to propagate; on other boards they would only cost time.
// Perimeter budget: the slack (black cells + 1 + h + w - sum of the smallest r + c of the islands)
// must be below this.
const PERIMETER_SLACK_LIMIT: i32 = 20;
// Lattice point cover: its right-hand side must be below this.
const COVER_BUDGET_LIMIT: i32 = 20;
// Row / column counts of the cells outside the islands of known size: these cells must be less
// than this percentage of the board.
const REST_PERCENT_LIMIT: i32 = 30;

pub fn solve_nurikabe(clues: &[Vec<Option<i32>>]) -> Option<Vec<Vec<Option<bool>>>> {
    solve_nurikabe_with_model(clues, DEFAULT_MODEL)
}

#[doc(hidden)]
pub fn solve_nurikabe_with_model(
    clues: &[Vec<Option<i32>>],
    model: NurikabeModel,
) -> Option<Vec<Vec<Option<bool>>>> {
    let (h, w) = util::infer_shape(clues);

    let mut solver = Solver::new();
    let is_black = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(is_black);

    add_constraints(clues, &mut solver, is_black, model);

    solver.irrefutable_facts().map(|f| f.get(is_black))
}

pub fn enumerate_answers_nurikabe(
    clues: &[Vec<Option<i32>>],
    num_max_answers: usize,
) -> Vec<Vec<Vec<bool>>> {
    enumerate_answers_nurikabe_with_model(clues, num_max_answers, DEFAULT_MODEL)
}

#[doc(hidden)]
pub fn enumerate_answers_nurikabe_with_model(
    clues: &[Vec<Option<i32>>],
    num_max_answers: usize,
    model: NurikabeModel,
) -> Vec<Vec<Vec<bool>>> {
    let (h, w) = util::infer_shape(clues);

    let mut solver = Solver::new();
    let is_black = &solver.bool_var_2d((h, w));
    solver.add_answer_key_bool(is_black);

    add_constraints(clues, &mut solver, is_black, model);

    solver
        .answer_iter()
        .take(num_max_answers)
        .map(|f| f.get_unwrap(is_black))
        .collect()
}

fn add_constraints(
    clues: &[Vec<Option<i32>>],
    solver: &mut Solver,
    is_black: &BoolVarArray2D,
    model: NurikabeModel,
) {
    match model {
        NurikabeModel::GroupId => add_constraints_group_id(clues, solver, is_black),
        NurikabeModel::Reachable => add_constraints_reachable(clues, solver, is_black, true),
    }
}

fn add_constraints_group_id(
    clues: &[Vec<Option<i32>>],
    solver: &mut Solver,
    is_black: &BoolVarArray2D,
) {
    let (h, w) = util::infer_shape(clues);

    let mut clue_pos = vec![];
    for y in 0..h {
        for x in 0..w {
            if let Some(n) = clues[y][x] {
                clue_pos.push((y, x, n));
            }
        }
    }

    let group_id = solver.int_var_2d((h, w), 0, clue_pos.len() as i32);
    solver.add_expr(is_black.iff(group_id.eq(0)));

    graph::active_vertices_connected_2d(solver, is_black);
    for i in 1..=clue_pos.len() {
        graph::active_vertices_connected_2d(solver, group_id.eq(i as i32));
    }

    solver.add_expr(
        (!is_black.conv2d_or((2, 1))).imp(
            group_id
                .slice((..(h - 1), ..))
                .eq(group_id.slice((1.., ..))),
        ),
    );
    solver.add_expr(
        (!is_black.conv2d_or((1, 2))).imp(
            group_id
                .slice((.., ..(w - 1)))
                .eq(group_id.slice((.., 1..))),
        ),
    );
    solver.add_expr(!is_black.conv2d_and((2, 2)));

    for (i, &(y, x, n)) in clue_pos.iter().enumerate() {
        solver.add_expr(group_id.at((y, x)).eq((i + 1) as i32));
        if n > 0 {
            solver.add_expr(group_id.eq((i + 1) as i32).count_true().eq(n));
        }
    }
}

fn manhattan(a: (usize, usize), b: (usize, usize)) -> usize {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}

/// Cells that may belong to the island of clue `n` at `(y, x)`.
/// Finite `n > 0` is the open Manhattan ball `dist < n`; unknown size (`n <= 0`) is the whole board.
fn island_region(h: usize, w: usize, y: usize, x: usize, n: i32) -> Vec<(usize, usize)> {
    let mut region = Vec::new();
    for yy in 0..h {
        for xx in 0..w {
            if n <= 0 || manhattan((yy, xx), (y, x)) < n as usize {
                region.push((yy, xx));
            }
        }
    }
    region
}

// The smallest r + c for an island of n cells occupying r rows and c columns.
fn smallest_span(n: i32) -> i32 {
    (1..=n).map(|r| r + (n + r - 1) / r).min().unwrap_or(0)
}

struct RedundantConstraints {
    perimeter: bool,
    diagonal_pairs: Vec<(usize, usize)>,
    cover_budget: Option<i32>,
    rest_total: Option<i32>,
    black_total: i32,
}

impl RedundantConstraints {
    fn new(h: usize, w: usize, clue_pos: &[(usize, usize, i32)], enabled: bool) -> Self {
        let all_known = clue_pos.iter().all(|&(_, _, n)| n > 0);
        let known_total = clue_pos.iter().map(|&(_, _, n)| n.max(0)).sum::<i32>();
        let rest_total = (h * w) as i32 - known_total;
        let perimeter = enabled
            && all_known
            && rest_total + 1 + (h + w) as i32
                - clue_pos
                    .iter()
                    .map(|&(_, _, n)| smallest_span(n))
                    .sum::<i32>()
                < PERIMETER_SLACK_LIMIT;
        let mut diagonal_pairs = vec![];
        if enabled && all_known {
            let mut ids = vec![vec![None; w]; h];
            for (i, &(y, x, _)) in clue_pos.iter().enumerate() {
                ids[y][x] = Some(i);
            }
            for (i, &(y, x, _)) in clue_pos.iter().enumerate() {
                if y + 1 == h {
                    continue;
                }
                for xx in [x + 1, x.wrapping_sub(1)] {
                    if xx < w {
                        if let Some(j) = ids[y + 1][xx] {
                            diagonal_pairs.push((i, j));
                        }
                    }
                }
            }
        }
        let cover_budget =
            clue_pos.iter().map(|&(_, _, n)| 2 * n + 2).sum::<i32>() - ((h - 1) * (w - 1)) as i32;
        Self {
            perimeter,
            diagonal_pairs,
            cover_budget: (enabled && all_known && cover_budget < COVER_BUDGET_LIMIT)
                .then_some(cover_budget),
            rest_total: (enabled
                && known_total > 0
                && rest_total * 100 < REST_PERCENT_LIMIT * (h * w) as i32)
                .then_some(rest_total),
            black_total: rest_total,
        }
    }
}

fn add_constraints_reachable(
    clues: &[Vec<Option<i32>>],
    solver: &mut Solver,
    is_black: &BoolVarArray2D,
    redundant: bool,
) {
    let (h, w) = util::infer_shape(clues);

    let mut clue_pos = vec![];
    for y in 0..h {
        for x in 0..w {
            if let Some(n) = clues[y][x] {
                clue_pos.push((y, x, n));
            }
        }
    }

    let constraints = RedundantConstraints::new(h, w, &clue_pos, redundant);
    let mut ring_members = vec![false; clue_pos.len()];
    for &(i, j) in &constraints.diagonal_pairs {
        ring_members[i] = true;
        ring_members[j] = true;
    }

    graph::active_vertices_connected_2d(solver, is_black);
    solver.add_expr(!is_black.conv2d_and((2, 2)));

    let mut spans = vec![];
    let mut extents = vec![None; clue_pos.len()];
    let mut islands = Vec::with_capacity(clue_pos.len());
    let mut regions = Vec::with_capacity(clue_pos.len());
    let mut in_region = Vec::with_capacity(clue_pos.len());
    for &(y, x, n) in &clue_pos {
        islands.push(solver.bool_var_2d((h, w)));
        let region = island_region(h, w, y, x, n);
        let mut mask = vec![vec![false; w]; h];
        for &(yy, xx) in &region {
            mask[yy][xx] = true;
        }
        regions.push(region);
        in_region.push(mask);
    }

    for i in 0..clue_pos.len() {
        let island = &islands[i];
        solver.add_expr(island.imp(!is_black));

        for y in 0..h {
            for x in 0..w {
                if !in_region[i][y][x] {
                    solver.add_expr(!island.at((y, x)));
                }
            }
        }
        graph::active_vertices_connected_2d_region(solver, island, &regions[i]);

        let (y, x, n) = clue_pos[i];
        solver.add_expr(island.at((y, x)));
        for (j, &(yj, xj, _)) in clue_pos.iter().enumerate() {
            if i != j {
                solver.add_expr(!island.at((yj, xj)));
            }
        }
        if n > 0 {
            solver.add_expr(island.count_true().eq(n));
        }

        if constraints.perimeter || ring_members[i] {
            let rows = &solver.bool_var_1d(h);
            let cols = &solver.bool_var_1d(w);
            for yy in 0..h {
                solver.add_expr(rows.at(yy).iff(island.slice_fixed_y((yy, ..)).any()));
            }
            for xx in 0..w {
                solver.add_expr(cols.at(xx).iff(island.slice_fixed_x((.., xx)).any()));
            }
            let r = solver.int_var(1, h as i32);
            let c = solver.int_var(1, w as i32);
            solver.add_expr(rows.count_true().eq(&r));
            solver.add_expr(cols.count_true().eq(&c));
            // The bounding rectangle must contain all n cells (r * c >= n).
            for a in 1..=(h as i32) {
                let need = (n + a - 1) / a;
                if need > 1 {
                    solver.add_expr(r.le(a).imp(c.ge(need)));
                }
            }
            for b in 1..=(w as i32) {
                let need = (n + b - 1) / b;
                if need > 1 {
                    solver.add_expr(c.le(b).imp(r.ge(need)));
                }
            }
            extents[i] = Some(r.expr() + c.expr());
            // A connected island occupies at most n + 1 rows and columns in total.
            let s = solver.int_var(smallest_span(n), ((h + w) as i32).min(n + 1));
            solver.add_expr((r.expr() + c.expr()).eq(&s));
            spans.push(s);
        }

        solver.add_expr(
            (island.slice((..(h - 1), ..)) & !is_black.slice((1.., ..)))
                .imp(island.slice((1.., ..))),
        );
        solver.add_expr(
            (island.slice((1.., ..)) & !is_black.slice((..(h - 1), ..)))
                .imp(island.slice((..(h - 1), ..))),
        );
        solver.add_expr(
            (island.slice((.., ..(w - 1))) & !is_black.slice((.., 1..)))
                .imp(island.slice((.., 1..))),
        );
        solver.add_expr(
            (island.slice((.., 1..)) & !is_black.slice((.., ..(w - 1))))
                .imp(island.slice((.., ..(w - 1)))),
        );
    }

    for y in 0..h {
        for x in 0..w {
            let members: Vec<_> = islands
                .iter()
                .enumerate()
                .filter(|(i, _)| in_region[*i][y][x])
                .map(|(_, island)| island.at((y, x)))
                .collect();
            if members.is_empty() {
                solver.add_expr(is_black.at((y, x)));
            } else {
                solver.add_expr(count_true(members).eq(is_black.at((y, x)).ite(0, 1)));
            }
        }
    }
    for &(i, j) in &constraints.diagonal_pairs {
        // One of the two islands is inside the closed curve made of a black path between the two
        // cells that touch both clues and the diagonal step between these two cells.
        // The inner island cannot touch the board boundary, and its surrounding black cells
        // number at least 2(r + c) + 3.
        let inside = solver.bool_var();
        for (k, chosen) in [(i, inside.expr()), (j, !inside.expr())] {
            if let Some(extent) = &extents[k] {
                solver.add_expr(chosen.imp(extent.le((constraints.black_total - 3).div_euclid(2))));
            }
            for y in 0..h {
                for x in 0..w {
                    if (y == 0 || y == h - 1 || x == 0 || x == w - 1) && in_region[k][y][x] {
                        solver.add_expr(chosen.imp(!islands[k].at((y, x))));
                    }
                }
            }
        }
    }
    if let Some(rest_total) = constraints.rest_total {
        // An island of unknown size that is not the whole board touches a black cell, so the
        // black cells together with these islands are connected. Their row and column counts
        // each sum to rest_total, and any cut separating two occupied sides must be crossed.
        let rest = &solver.bool_var_2d((h, w));
        for y in 0..h {
            for x in 0..w {
                let members: Vec<_> = (0..clue_pos.len())
                    .filter(|&i| clue_pos[i].2 > 0 && in_region[i][y][x])
                    .map(|i| islands[i].at((y, x)))
                    .collect();
                if members.is_empty() {
                    solver.add_expr(rest.at((y, x)));
                } else {
                    solver.add_expr(rest.at((y, x)).iff(!any(members)));
                }
            }
        }
        let cols = &solver.int_var_1d(w, 0, h as i32);
        let rows = &solver.int_var_1d(h, 0, w as i32);
        for x in 0..w {
            solver.add_expr(rest.slice_fixed_x((.., x)).count_true().eq(cols.at(x)));
            let left = rest.slice((.., ..=x)).any();
            let right = rest.slice((.., x..)).any();
            solver.add_expr((left & right).imp(cols.at(x).ge(1)));
            if x + 1 < w {
                let left = rest.slice((.., ..=x)).any();
                let right = rest.slice((.., (x + 1)..)).any();
                let across = (rest.slice_fixed_x((.., x)) & rest.slice_fixed_x((.., x + 1))).any();
                solver.add_expr((left & right).imp(across));
            }
        }
        for y in 0..h {
            solver.add_expr(rest.slice_fixed_y((y, ..)).count_true().eq(rows.at(y)));
            let up = rest.slice((..=y, ..)).any();
            let down = rest.slice((y.., ..)).any();
            solver.add_expr((up & down).imp(rows.at(y).ge(1)));
            if y + 1 < h {
                let up = rest.slice((..=y, ..)).any();
                let down = rest.slice(((y + 1).., ..)).any();
                let across = (rest.slice_fixed_y((y, ..)) & rest.slice_fixed_y((y + 1, ..))).any();
                solver.add_expr((up & down).imp(across));
            }
        }
        solver.add_expr(cols.sum().eq(rest_total));
        solver.add_expr(rows.sum().eq(rest_total));
    }
    if let Some(budget) = constraints.cover_budget {
        // An island of n cells touches 2n + 2 lattice points, minus one per white 2x2
        // and two per hole. Every inner lattice point must touch white cells. Two
        // diagonally opposite white cells at a point belong to different islands.
        let mut terms = vec![];
        for py in 0..=h {
            for px in 0..=w {
                if !(py == 0 || py == h || px == 0 || px == w) {
                    continue;
                }
                let mut cells = vec![];
                for (dy, dx) in [(0usize, 0usize), (0, 1), (1, 0), (1, 1)] {
                    if py + dy >= 1 && py + dy <= h && px + dx >= 1 && px + dx <= w {
                        cells.push(!is_black.at((py + dy - 1, px + dx - 1)));
                    }
                }
                terms.push(any(cells));
            }
        }
        for y in 0..h - 1 {
            for x in 0..w - 1 {
                let (a, b, c, d) = (
                    is_black.at((y, x)),
                    is_black.at((y, x + 1)),
                    is_black.at((y + 1, x)),
                    is_black.at((y + 1, x + 1)),
                );
                terms.push(!a.clone() & b.clone() & c.clone() & !d.clone());
                terms.push(a.clone() & !b.clone() & !c.clone() & d.clone());
                terms.push(!a & !b & !c & !d);
            }
        }
        solver.add_expr(count_true(terms).le(budget));
    }
    if constraints.perimeter {
        // The sides of the black cells: 4 B = 2 (black pairs) + (black-white pairs) + (sides on
        // the border), and the black cells are connected, so black pairs >= B - 1. The perimeter
        // of the islands is the black-white pairs plus the sides of the white cells on the border.
        // Each island perimeter is at least twice its number of rows and columns.
        let mut terms = vec![];
        for y in 0..h {
            for x in 0..w {
                let sides =
                    (y == 0) as i32 + (y == h - 1) as i32 + (x == 0) as i32 + (x == w - 1) as i32;
                if sides > 0 {
                    terms.push(is_black.at((y, x)).ite(sides, 0));
                }
            }
        }
        for span in &spans {
            terms.push(span.expr());
        }
        solver.add_expr(sum(terms).le(constraints.black_total + (1 + h + w) as i32));
    }
}

type Problem = Vec<Vec<Option<i32>>>;

fn combinator() -> impl Combinator<Problem> {
    Grid::new(Choice::new(vec![
        Box::new(Optionalize::new(HexInt)),
        Box::new(Spaces::new(None, 'g')),
        Box::new(Dict::new(Some(-1), ".")),
    ]))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    problem_to_url(combinator(), "nurikabe", problem.clone())
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["nurikabe"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nurikabe_redundant_constraints_keep_answers() {
        let mut state = 0x2545f4914f6cdd1du64;
        let mut next = |bound: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) % bound
        };
        let mut activated = [0; 4];
        let mut satisfiable = [0; 4];
        for round in 0..600 {
            let diagonal = round >= 400;
            let h = if diagonal { 3 + next(2) } else { 1 + next(4) } as usize;
            let w = if diagonal { 3 + next(2) } else { 1 + next(4) } as usize;
            let mut problem = vec![vec![None; w]; h];
            if diagonal {
                let y = next((h - 1) as u64) as usize;
                let x = next((w - 1) as u64) as usize;
                let a = Some(1 + next(3) as i32);
                let b = Some(1 + next(3) as i32);
                if next(2) == 0 {
                    problem[y][x] = a;
                    problem[y + 1][x + 1] = b;
                } else {
                    problem[y][x + 1] = a;
                    problem[y + 1][x] = b;
                }
            } else {
                for _ in 0..1 + next(4) {
                    let (y, x) = (next(h as u64) as usize, next(w as u64) as usize);
                    problem[y][x] = Some(if next(5) == 0 {
                        -1
                    } else {
                        1 + next((h * w) as u64) as i32
                    });
                }
            }
            let mut clue_pos = vec![];
            for y in 0..h {
                for x in 0..w {
                    if let Some(n) = problem[y][x] {
                        clue_pos.push((y, x, n));
                    }
                }
            }
            let constraints = RedundantConstraints::new(h, w, &clue_pos, true);
            let active = [
                constraints.perimeter,
                !constraints.diagonal_pairs.is_empty(),
                constraints.cover_budget.is_some(),
                constraints.rest_total.is_some(),
            ];
            let enumerate = |redundant| {
                let mut solver = Solver::new();
                let is_black = &solver.bool_var_2d((h, w));
                solver.add_answer_key_bool(is_black);
                add_constraints_reachable(&problem, &mut solver, is_black, redundant);
                let mut answers: Vec<_> = solver
                    .answer_iter()
                    .map(|f| f.get_unwrap(is_black))
                    .collect();
                answers.sort();
                answers
            };
            let expected = enumerate(false);
            assert_eq!(expected, enumerate(true), "{problem:?}");
            for i in 0..4 {
                if active[i] {
                    activated[i] += 1;
                    if !expected.is_empty() {
                        satisfiable[i] += 1;
                    }
                }
            }
        }
        println!("Activated: {activated:?}; satisfiable: {satisfiable:?}");
        assert!(satisfiable.iter().all(|&count| count > 0));
    }

    fn problem_for_tests() -> Problem {
        vec![
            vec![None, None, None, None, None, None],
            vec![None, Some(8), None, None, None, None],
            vec![None, None, None, None, Some(8), None],
            vec![None, None, Some(9), None, None, None],
            vec![None, None, None, None, None, None],
            vec![None, None, None, None, None, None],
        ]
    }

    fn answers_match(problem: &[Vec<Option<i32>>]) {
        let group_id = enumerate_answers_nurikabe_with_model(problem, 3, NurikabeModel::GroupId);
        let reachable = enumerate_answers_nurikabe_with_model(problem, 3, NurikabeModel::Reachable);
        assert_eq!(group_id, reachable);
        assert_eq!(group_id.len(), 1);
    }

    #[test]
    #[rustfmt::skip]
    fn test_nurikabe_problem() {
        let problem = problem_for_tests();
        let ans = solve_nurikabe(&problem);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = vec![
            vec![Some(false), Some(false), None, Some(false), Some(false), None],
            vec![None, Some(false), None, None, None, None],
            vec![None, Some(true), Some(true), Some(true), Some(false), Some(false)],
            vec![Some(false), None, Some(false), Some(true), None, None],
            vec![Some(false), None, Some(false), None, Some(false), Some(false)],
            vec![Some(false), None, Some(false), None, Some(false), Some(false)],
        ];
        assert_eq!(ans, expected);
        assert_eq!(
            solve_nurikabe_with_model(&problem, NurikabeModel::GroupId),
            Some(expected)
        );
    }

    #[test]
    fn test_nurikabe_encodings_agree() {
        answers_match(&[
            vec![Some(1), None, Some(1)],
            vec![None, None, None],
            vec![Some(1), None, Some(1)],
        ]);
        answers_match(&[
            vec![Some(-1), None, Some(1)],
            vec![None, None, None],
            vec![Some(1), None, Some(1)],
        ]);
        assert_eq!(island_region(4, 4, 0, 0, 2).len(), 3);
        assert_eq!(island_region(3, 3, 0, 0, -1).len(), 9);
    }

    #[test]
    fn test_nurikabe_serializer() {
        let problem = problem_for_tests();
        let url = "https://puzz.link/p?nurikabe/6/6/m8n8i9u";
        crate::util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
