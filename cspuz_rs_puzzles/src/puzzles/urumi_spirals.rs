use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_pzprxs, url_to_problem, Choice, Combinator, Dict, Grid, HexInt, Optionalize,
    Spaces,
};
use cspuz_rs::solver::Solver;

const DIRS: [(i32, i32); 4] = [(-1, 0), (0, -1), (1, 0), (0, 1)];

pub fn solve_urumi_spirals(
    clues: &[Vec<Option<i32>>],
) -> Option<graph::BoolGridEdgesIrrefutableFacts> {
    let (h, w) = util::infer_shape(clues);

    let mut solver = Solver::new();
    let is_line = &graph::BoolGridEdges::new(&mut solver, (h - 1, w - 1));
    solver.add_answer_key_bool(&is_line.horizontal);
    solver.add_answer_key_bool(&is_line.vertical);

    let mut clue_max = 0;
    for y in 0..h {
        for x in 0..w {
            if let Some(n) = clues[y][x] {
                if n <= 0 {
                    clue_max = (h * w) as i32;
                }
                clue_max = clue_max.max(n);
            }
        }
    }
    let max_seg_len = h.max(w) as i32 - 1;
    let total_rank = &solver.int_var_2d((h, w), 0, clue_max);
    let seg_len = &solver.int_var_2d((h, w), 0, max_seg_len);
    let seg_rank = &solver.int_var_2d((h, w), 0, max_seg_len);

    // -1: no direction, 0: up, 1: left, 2: down, 3: right
    let outbound_dir = &solver.int_var_2d((h, w), -1, 3);
    let inbound_dir = &solver.int_var_2d((h, w), -1, 3);

    solver.add_expr(
        is_line
            .horizontal
            .iff(outbound_dir.slice((.., ..(w - 1))).eq(3) | outbound_dir.slice((.., 1..)).eq(1)),
    );
    solver.add_expr(
        is_line
            .vertical
            .iff(outbound_dir.slice((..(h - 1), ..)).eq(2) | outbound_dir.slice((1.., ..)).eq(0)),
    );

    for y in 0..h {
        for x in 0..w {
            for d in 0..4 {
                let (dy, dx) = DIRS[d as usize];
                let y2 = y as i32 + dy;
                let x2 = x as i32 + dx;
                if !(0 <= y2 && y2 < h as i32 && 0 <= x2 && x2 < w as i32) {
                    solver.add_expr(outbound_dir.at((y, x)).ne(d));
                    solver.add_expr(inbound_dir.at((y, x)).ne(d));
                    continue;
                }
                let y2 = y2 as usize;
                let x2 = x2 as usize;

                solver.add_expr(
                    outbound_dir
                        .at((y, x))
                        .eq(d)
                        .iff(inbound_dir.at((y2, x2)).eq(d ^ 2)),
                );
            }
        }
    }

    for y in 0..h {
        for x in 0..w {
            if let Some(n) = clues[y][x] {
                if n > 0 {
                    solver.add_expr(total_rank.at((y, x)).eq(n));
                }
                solver.add_expr(inbound_dir.at((y, x)).eq(-1));
                solver.add_expr(outbound_dir.at((y, x)).ne(-1));
                solver.add_expr(seg_len.at((y, x)).ge(1));
                solver.add_expr(seg_len.at((y, x)).eq(seg_rank.at((y, x))));
            } else {
                solver.add_expr(inbound_dir.at((y, x)).ne(-1));
            }

            // terminal
            solver.add_expr(
                outbound_dir
                    .at((y, x))
                    .eq(-1)
                    .imp(total_rank.at((y, x)).eq(0) & seg_rank.at((y, x)).eq(0)),
            );

            for d in 0..4 {
                let (dy, dx) = DIRS[d as usize];
                let y2 = y as i32 + dy;
                let x2 = x as i32 + dx;
                if !(0 <= y2 && y2 < h as i32 && 0 <= x2 && x2 < w as i32) {
                    continue;
                }
                let y2 = y2 as usize;
                let x2 = x2 as usize;

                // total_rank decreases by one
                solver.add_expr(
                    outbound_dir
                        .at((y, x))
                        .eq(d)
                        .imp(total_rank.at((y2, x2)).eq(total_rank.at((y, x)) - 1)),
                );

                // cannot turn left
                solver.add_expr(
                    outbound_dir
                        .at((y, x))
                        .eq(d)
                        .imp(inbound_dir.at((y, x)).ne((d + 1) % 4)),
                );

                // go straight (or (y, x) is source)
                solver.add_expr(
                    (outbound_dir.at((y, x)).eq(d)
                        & (inbound_dir.at((y, x)).eq(-1) | inbound_dir.at((y, x)).eq(d ^ 2)))
                    .imp(
                        seg_len.at((y2, x2)).eq(seg_len.at((y, x)))
                            & seg_rank.at((y2, x2)).eq(seg_rank.at((y, x)) - 1),
                    ),
                );

                // turn right
                solver.add_expr(
                    (outbound_dir.at((y, x)).eq(d) & inbound_dir.at((y, x)).eq((d + 3) % 4)).imp(
                        seg_rank.at((y, x)).eq(0)
                            & seg_len.at((y2, x2)).le(seg_len.at((y, x)))
                            & seg_rank.at((y2, x2)).eq(seg_len.at((y2, x2)) - 1),
                    ),
                );
            }
        }
    }

    solver.irrefutable_facts().map(|f| f.get(is_line))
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
    problem_to_url_pzprxs(combinator(), "urumi", problem.clone())
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["urumi"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        vec![
            vec![Some(-1), None, None, None, Some(4)],
            vec![None, None, None, None, None],
            vec![None, None, None, None, None],
            vec![Some(4), None, Some(2), None, None],
        ]
    }

    #[test]
    fn test_urumi_problem() {
        let problem = problem_for_tests();
        let ans = solve_urumi_spirals(&problem);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = graph::BoolGridEdgesIrrefutableFacts {
            horizontal: crate::util::tests::to_option_bool_2d([
                [1, 1, 1, 0],
                [1, 1, 0, 0],
                [0, 0, 1, 0],
                [0, 1, 0, 1],
            ]),
            vertical: crate::util::tests::to_option_bool_2d([
                [0, 0, 0, 1, 1],
                [1, 0, 0, 1, 1],
                [1, 1, 0, 0, 1],
            ]),
        };
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_urumi_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?urumi/5/4/.i4p4g2h";
        crate::util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }
}
