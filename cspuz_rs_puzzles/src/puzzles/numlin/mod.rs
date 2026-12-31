use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url, url_to_problem, Choice, Combinator, Dict, Grid, HexInt, Optionalize, Spaces,
};
use cspuz_rs::solver::{all, any, Config, DecisionSolveOutcome, Solver};

mod flow;
mod propagator;

pub fn enumerate_answers_numlin(
    clues: &[Vec<Option<i32>>],
    num_max_answers: usize,
) -> Vec<graph::BoolGridEdgesModel> {
    enumerate_answers_numlin_impl(clues, num_max_answers, true)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Encoding {
    Reference,
    Path,
    PathWithFlow,
}

pub fn enumerate_answers_numlin_impl(
    clues: &[Vec<Option<i32>>],
    num_max_answers: usize,
    use_propagator: bool,
) -> Vec<graph::BoolGridEdgesModel> {
    let (h, w) = util::infer_shape(clues);

    // On small boards the extra encoding generally costs more than it
    // saves. This crossover is a performance heuristic only.
    let encoding = if !use_propagator {
        Encoding::Reference
    } else if h * w < 15 * 15 {
        Encoding::Path
    } else {
        Encoding::PathWithFlow
    };
    enumerate_with_encoding(clues, num_max_answers, encoding)
}

// A downward turn forces the same turn one step diagonally below it
// until the chain hits a clue. Without such a clue it eventually hits a
// forbidden boundary turn. Expose that consequence as a binary clause
// at the start of the chain, before either edge has been chosen.
fn forbid_dead_turns(
    solver: &mut Solver,
    clues: &[Vec<Option<i32>>],
    lines: &graph::BoolGridEdges,
) {
    let (h, w) = util::infer_shape(clues);
    // Store the bottommost clue row on each diagonal. Row zero also
    // works as the sentinel since only clues strictly below count.
    let mut down_left = vec![0; h + w - 1];
    let mut down_right = vec![0; h + w - 1];
    for (y, row) in clues.iter().enumerate() {
        for (x, clue) in row.iter().enumerate() {
            if clue.is_some() {
                down_left[y + x] = y;
                down_right[y + (w - 1 - x)] = y;
            }
        }
    }

    for y in 0..h - 1 {
        for x in 0..w {
            if clues[y][x].is_some() {
                continue;
            }
            if x > 0 && down_left[y + x] <= y {
                solver.add_expr(!(lines.horizontal.at((y, x - 1)) & lines.vertical.at((y, x))));
            }
            if x + 1 < w && down_right[y + (w - 1 - x)] <= y {
                solver.add_expr(!(lines.horizontal.at((y, x)) & lines.vertical.at((y, x))));
            }
        }
    }
}

// A U-shaped detour needs a clue in its inner wedge. Otherwise the
// no-shortcut rule requires a used vertex between the arms. Such vertices
// have degree two and cannot connect to the run or its arms, so they form
// a shorter U inside the same wedge. Repeating leads to a 2x2 detour or
// a single vertex with no second exit.
fn forbid_empty_detours(
    solver: &mut Solver,
    clues: &[Vec<Option<i32>>],
    lines: &graph::BoolGridEdges,
) {
    // Bound the number and size of redundant clauses on long, sparse boards.
    const MAX_RUN: usize = 32;
    let (h, w) = util::infer_shape(clues);
    for y in 0..h {
        for x in 0..w {
            if clues[y][x].is_some() {
                continue;
            }
            for horizontal in [true, false] {
                // Local coordinates along the run and perpendicular to it.
                let (start, end, row, rows, along, across) = if horizontal {
                    (x, w, y, h, &lines.horizontal, &lines.vertical)
                } else {
                    (y, h, x, w, &lines.vertical, &lines.horizontal)
                };
                let pos = |i, j| if horizontal { (j, i) } else { (i, j) };
                for positive in [true, false] {
                    let depth = if positive { rows - 1 - row } else { row };
                    if depth == 0 {
                        continue;
                    }
                    let side = if positive { row } else { row - 1 };
                    let mut edges = vec![across.at(pos(start, side))];
                    for k in 1..=(end - 1 - start).min(MAX_RUN) {
                        let last = start + k;
                        let (r, c) = pos(last, row);
                        if clues[r][c].is_some() {
                            break;
                        }
                        // Extending to length k adds just the diagonal i+j=k
                        // to the wedge 1 <= j <= min(i, k-i). Once a clue
                        // enters the wedge it stays there for all longer runs.
                        if (1..=depth.min(k / 2)).any(|j| {
                            let (r, c) = pos(last - j, if positive { row + j } else { row - j });
                            clues[r][c].is_some()
                        }) {
                            break;
                        }
                        edges.push(along.at(pos(last - 1, row)));
                        if k >= 2 {
                            // Length one is covered by the 2x2 rule.
                            let arm = across.at(pos(last, side));
                            solver.add_expr(!all(edges.iter().cloned().chain([arm])));
                        }
                    }
                }
            }
        }
    }
}

fn enumerate_with_encoding(
    clues: &[Vec<Option<i32>>],
    num_max_answers: usize,
    encoding: Encoding,
) -> Vec<graph::BoolGridEdgesModel> {
    let (h, w) = util::infer_shape(clues);
    let mut solver = if encoding == Encoding::PathWithFlow {
        // Log encoding and linear decomposition can leave auxiliary variables
        // unassigned even after all flow heights are fixed.
        Solver::with_config(Config {
            use_log_encoding: false,
            force_use_log_encoding: false,
            domain_product_threshold: usize::MAX,
            // Encode the flow difference inequalities as binary clauses.
            native_linear_encoding_terms: 0,
            ..Config::default()
        })
    } else {
        Solver::new()
    };

    let is_line = graph::GridEdges::new(&mut solver, (h - 1, w - 1));

    for y in 0..h {
        for x in 0..w {
            if clues[y][x].is_some() {
                solver.add_expr(is_line.vertex_neighbors((y, x)).count_true().eq(1));
            } else {
                solver.add_expr(
                    is_line.vertex_neighbors((y, x)).count_true().eq(0)
                        | is_line.vertex_neighbors((y, x)).count_true().eq(2),
                );
            }
        }
    }

    // forbid trivial detour
    for y in 0..(h - 1) {
        for x in 0..(w - 1) {
            solver.add_expr(is_line.cell_neighbors((y, x)).count_true().le(2));
        }
    }

    // L-shape canonization. Split the two consequences so that normalization
    // does not introduce a selector that can remain unset once all edges are known.
    for y in 0..(h - 1) {
        for x in 0..(w - 1) {
            if clues[y + 1][x + 1].is_none() {
                if y == h - 2 || x == w - 2 {
                    solver.add_expr(!(is_line.horizontal.at((y, x)) & is_line.vertical.at((y, x))));
                } else {
                    let turn = is_line.horizontal.at((y, x)) & is_line.vertical.at((y, x));
                    solver.add_expr(turn.imp(is_line.horizontal.at((y + 1, x + 1))));
                    solver.add_expr(turn.imp(is_line.vertical.at((y + 1, x + 1))));
                }
            }

            if clues[y + 1][x].is_none() {
                if y == h - 2 || x == 0 {
                    solver.add_expr(
                        !(is_line.horizontal.at((y, x)) & is_line.vertical.at((y, x + 1))),
                    );
                } else {
                    let turn = is_line.horizontal.at((y, x)) & is_line.vertical.at((y, x + 1));
                    solver.add_expr(turn.imp(is_line.horizontal.at((y + 1, x - 1))));
                    solver.add_expr(turn.imp(is_line.vertical.at((y + 1, x))));
                }
            }
        }
    }

    let heights = if encoding == Encoding::PathWithFlow {
        flow::add_constraints(&mut solver, clues, &is_line)
    } else {
        None
    };

    let mut max_clue = 0;
    for y in 0..h {
        for x in 0..w {
            if let Some(n) = clues[y][x] {
                max_clue = max_clue.max(n);
            }
        }
    }

    let cell_clue_id = &solver.int_var_2d((h, w), 0, max_clue);
    for y in 0..h {
        for x in 0..w {
            if let Some(n) = clues[y][x] {
                solver.add_expr(cell_clue_id.at((y, x)).eq(n));
            } else if heights.is_some() {
                // Paths propagate their clue IDs. Unused cells need a fixed ID too.
                solver.add_expr(
                    is_line.vertex_neighbors((y, x)).any() | cell_clue_id.at((y, x)).eq(0),
                );
            }
        }
    }

    solver.add_expr(
        is_line.horizontal.imp(
            cell_clue_id
                .slice((.., 1..))
                .eq(cell_clue_id.slice((.., ..(w - 1)))),
        ),
    );
    solver.add_expr(
        is_line.vertical.imp(
            cell_clue_id
                .slice((1.., ..))
                .eq(cell_clue_id.slice((..(h - 1), ..))),
        ),
    );

    if encoding != Encoding::Reference {
        if encoding == Encoding::PathWithFlow {
            forbid_dead_turns(&mut solver, clues, &is_line);
            forbid_empty_detours(&mut solver, clues, &is_line);
        }
        let mut values = vec![];
        for y in 0..h {
            for x in 0..(w - 1) {
                values.push(is_line.horizontal.at((y, x)).expr());
            }
        }
        for y in 0..(h - 1) {
            for x in 0..w {
                values.push(is_line.vertical.at((y, x)).expr());
            }
        }
        for y in 0..h {
            for x in 0..w {
                values.push(is_line.vertex_neighbors((y, x)).any());
            }
        }

        solver.add_custom_constraint(
            Box::new(propagator::PathPropagator::new(h, w, clues)),
            values,
        );
    } else {
        #[cfg(test)]
        {
            // acyclic
            let mut graph = graph::Graph::new((h - 1) * (w - 1) + 1);
            let outside = (h - 1) * (w - 1);
            let mut indicator = vec![];

            for y in 0..h {
                for x in 0..(w - 1) {
                    let v1 = if y == 0 {
                        outside
                    } else {
                        (y - 1) * (w - 1) + x
                    };
                    let v2 = if y == h - 1 { outside } else { y * (w - 1) + x };
                    graph.add_edge(v1, v2);
                    indicator.push(!is_line.horizontal.at((y, x)));
                }
            }
            for y in 0..(h - 1) {
                for x in 0..w {
                    let v1 = if x == 0 {
                        outside
                    } else {
                        y * (w - 1) + (x - 1)
                    };
                    let v2 = if x == w - 1 { outside } else { y * (w - 1) + x };
                    graph.add_edge(v1, v2);
                    indicator.push(!is_line.vertical.at((y, x)));
                }
            }
            let is_active = vec![cspuz_rs::solver::TRUE; graph.n_vertices()];
            graph::active_vertices_connected_via_active_edges(
                &mut solver,
                &is_active,
                &indicator,
                &graph,
            );

            // no detour
            let is_passed = &solver.bool_var_2d((h, w));
            for y in 0..h {
                for x in 0..w {
                    solver.add_expr(
                        is_passed
                            .at((y, x))
                            .iff(is_line.vertex_neighbors((y, x)).any()),
                    );
                }
            }
            for y in 0..h {
                for x in 0..(w - 1) {
                    solver.add_expr(
                        (!is_line.horizontal.at((y, x))
                            & is_passed.at((y, x))
                            & is_passed.at((y, x + 1)))
                        .imp(cell_clue_id.at((y, x)).ne(cell_clue_id.at((y, x + 1)))),
                    );
                }
                for x1 in 0..(w - 2) {
                    for x2 in (x1 + 2)..w {
                        solver.add_expr(
                            (is_passed.at((y, x1))
                                & is_passed.at((y, x2))
                                & !(is_passed.slice_fixed_y((y, (x1 + 1)..x2)).any()))
                            .imp(cell_clue_id.at((y, x1)).ne(cell_clue_id.at((y, x2)))),
                        );
                    }
                }
            }
            for x in 0..w {
                for y in 0..(h - 1) {
                    solver.add_expr(
                        (!is_line.vertical.at((y, x))
                            & is_passed.at((y, x))
                            & is_passed.at((y + 1, x)))
                        .imp(cell_clue_id.at((y, x)).ne(cell_clue_id.at((y + 1, x)))),
                    );
                }
                for y1 in 0..(h - 2) {
                    for y2 in (y1 + 2)..h {
                        solver.add_expr(
                            (is_passed.at((y1, x))
                                & is_passed.at((y2, x))
                                & !(is_passed.slice_fixed_x(((y1 + 1)..y2, x)).any()))
                            .imp(cell_clue_id.at((y1, x)).ne(cell_clue_id.at((y2, x)))),
                        );
                    }
                }
            }
        }

        #[cfg(not(test))]
        {
            panic!("use_propagator must be true in non-test code");
        }
    }

    if let Some(heights) = heights {
        let mut answers = vec![];
        while answers.len() < num_max_answers {
            let model = match solver.solve_with_decision_vars(&[], &heights) {
                DecisionSolveOutcome::Sat(model) => model,
                DecisionSolveOutcome::Unsat => break,
                DecisionSolveOutcome::Incomplete => {
                    panic!("flow heights did not determine the model")
                }
            };
            answers.push(model.get(&is_line));
            if answers.len() == num_max_answers {
                break;
            }
            // Exclude the edge pattern, independently of the flow representation.
            let different = any(is_line.as_sequence().into_iter().map(|edge| {
                if model.get(&edge) {
                    !edge
                } else {
                    edge.expr()
                }
            }));
            solver.add_expr(different);
        }
        return answers;
    }

    solver.add_answer_key_bool(&is_line.horizontal);
    solver.add_answer_key_bool(&is_line.vertical);
    solver
        .answer_iter()
        .take(num_max_answers)
        .map(|f| f.get_unwrap(&is_line))
        .collect()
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
    problem_to_url(combinator(), "numlin", problem.clone())
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["numlin"], url)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod instance_generator;
