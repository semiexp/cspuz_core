use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_with_context, url_to_problem, Choice, Choice2, Combinator, Context,
    ContextBasedGrid, Dict, Map, MultiDigit, NumSpaces, Optionalize, Size, SizeMapper, Spaces,
    Tuple2,
};
use cspuz_rs::solver::Solver;

pub fn solve_tentaisho(
    dots: &[Vec<Option<i32>>],
    holes: Option<&[Vec<bool>]>,
) -> Option<graph::BoolInnerGridEdgesIrrefutableFacts> {
    let (dh, dw) = util::infer_shape(dots);
    let (h, w) = ((dh + 1) / 2, (dw + 1) / 2);
    let mut fixed = util::Grid::new(h, w, None);
    let mut domains = vec![vec![vec![]; w]; h];
    if let Some(holes) = holes {
        for y in 0..h {
            for x in 0..w {
                if holes[y][x] {
                    fixed[(y, x)] = Some(-1);
                    domains[y][x].push(-1);
                }
            }
        }
    }

    // All cells touching a dot must belong to its galaxy.
    let mut centers = vec![];
    for y in 0..dh {
        for x in 0..dw {
            if dots[y][x].is_none() {
                continue;
            }
            for i in y / 2..=(y + 1) / 2 {
                for j in x / 2..=(x + 1) / 2 {
                    if fixed[(i, j)].replace(centers.len() as i32).is_some() {
                        return None;
                    }
                }
            }
            centers.push((y, x));
        }
    }

    let mut candidates = vec![];
    for (i, &(cy, cx)) in centers.iter().enumerate() {
        // Flood only through cells whose 180-degree partners are also available.
        let available = |y: i32, x: i32| {
            y >= 0
                && y < h as i32
                && x >= 0
                && x < w as i32
                && fixed[(y as usize, x as usize)].is_none_or(|j| j == i as i32)
        };
        let mut cells = vec![(cy / 2, cx / 2)];
        let mut g = graph::Graph::new(1);
        let mut index = util::Grid::new(h, w, None);
        index[cells[0]] = Some(0);
        let mut k = 0;
        while k < cells.len() {
            let (y, x) = cells[k];
            domains[y][x].push(i as i32);
            for (dy, dx) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let ny = y as i32 + dy;
                let nx = x as i32 + dx;
                if !available(ny, nx) || !available(cy as i32 - ny, cx as i32 - nx) {
                    continue;
                }
                let p = (ny as usize, nx as usize);
                let j = *index[p].get_or_insert_with(|| {
                    cells.push(p);
                    g.add_vertex()
                });
                if k < j {
                    g.add_edge(k, j);
                }
            }
            k += 1;
        }
        candidates.push((cells, g));
    }
    if domains.iter().flatten().any(|d| d.is_empty()) {
        return None;
    }

    let mut solver = Solver::new();
    let borders = &graph::BoolInnerGridEdges::new(&mut solver, (h, w));
    solver.add_answer_key_bool(&borders.horizontal);
    solver.add_answer_key_bool(&borders.vertical);
    let ids = &solver.int_var_2d_from_domains((h, w), &domains);
    for (i, (cells, g)) in candidates.iter().enumerate() {
        let (cy, cx) = centers[i];
        let active = ids.select(cells).eq(i as i32);
        graph::active_vertices_connected(&mut solver, &active, g);
        for (j, &(y, x)) in cells.iter().enumerate() {
            let q = (cy - y, cx - x);
            if (y, x) < q {
                solver.add_expr(active.at(j).iff(ids.at(q).eq(i as i32)));
            }
        }
    }
    solver.add_expr(
        borders
            .horizontal
            .iff(ids.slice((..h - 1, ..)).ne(ids.slice((1.., ..)))),
    );
    solver.add_expr(
        borders
            .vertical
            .iff(ids.slice((.., ..w - 1)).ne(ids.slice((.., 1..)))),
    );
    solver.irrefutable_facts().map(|f| f.get(borders))
}

type Problem = (Vec<Vec<Option<i32>>>, Option<Vec<Vec<bool>>>);

fn combinator() -> impl Combinator<Problem> {
    Size::new(Tuple2::new(
        SizeMapper::new(
            ContextBasedGrid::new(Choice::new(vec![
                Box::new(NumSpaces::new(1, 7)),
                Box::new(Spaces::new(None, 'g')),
            ])),
            |h, w| (h * 2 - 1, w * 2 - 1),
        ),
        Choice2::new(
            Optionalize::new(ContextBasedGrid::new(Map::new(
                MultiDigit::new(2, 5),
                |x| Some(if x { 1 } else { 0 }),
                |n| Some(n == 1),
            ))),
            Dict::new(None, ""),
        ),
    ))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let (h, w) = util::infer_shape(&problem.0);
    problem_to_url_with_context(
        combinator(),
        "tentaisho",
        problem.clone(),
        &Context::sized((h + 1) / 2, (w + 1) / 2),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["tentaisho"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tentaisho_problem() {
        // puzsq example problem by ゆずっこ (CC0) https://puzsq.logicpuzzle.app/puzzle/102308
        let (dots, holes) =
            deserialize_problem("https://puzz.link/p?tentaisho/6/6/kem6egerelaeqa468ei").unwrap();
        let ans = solve_tentaisho(&dots, holes.as_deref()).unwrap();
        assert_eq!(
            ans,
            graph::BoolInnerGridEdgesIrrefutableFacts {
                horizontal: util::tests::to_option_bool_2d([
                    [1, 0, 1, 1, 0, 0],
                    [0, 0, 1, 0, 1, 1],
                    [1, 1, 1, 0, 1, 1],
                    [1, 1, 1, 1, 0, 1],
                    [1, 0, 1, 0, 0, 1],
                ]),
                vertical: util::tests::to_option_bool_2d([
                    [0, 1, 0, 1, 0],
                    [1, 1, 0, 1, 0],
                    [1, 0, 1, 1, 0],
                    [0, 1, 0, 0, 0],
                    [0, 1, 1, 1, 1],
                    [1, 0, 1, 1, 0],
                ]),
            }
        );
    }

    #[test]
    fn test_tentaisho_serializer() {
        let mut dots = vec![vec![None; 5]; 3];
        dots[0][4] = Some(1);
        dots[1][1] = Some(0);
        let holes = util::tests::to_bool_2d([[0, 0, 0], [0, 0, 1]]);
        util::tests::serializer_test(
            (dots, Some(holes)),
            "https://puzz.link/p?tentaisho/3/2/j3eg0g",
            serialize_problem,
            deserialize_problem,
        );
    }
}
