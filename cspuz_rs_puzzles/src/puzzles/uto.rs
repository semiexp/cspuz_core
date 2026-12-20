use crate::util;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    url_to_problem, Choice, ContextBasedGrid, Dict, HexInt, NumSpaces, Optionalize, Size,
    SizeMapper, Spaces, Tuple2,
};
use cspuz_rs::solver::{any, BoolExpr, IntVar, Solver};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    U = 1,
    O = 2,
    T = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtoCell {
    Empty,
    Unused,
    Clue {
        // A dashed square allows any of the three shapes.
        shape: Option<Shape>,
        areas: [Option<i32>; 2],
    },
}

struct Rectangle {
    x1: IntVar,
    x2: IntVar,
    y1: IntVar,
    y2: IntVar,
}

impl Rectangle {
    fn new(solver: &mut Solver, h: usize, w: usize) -> Self {
        Self {
            x1: solver.int_var(0, w as i32),
            x2: solver.int_var(0, w as i32),
            y1: solver.int_var(0, h as i32),
            y2: solver.int_var(0, h as i32),
        }
    }

    fn nonempty(&self) -> BoolExpr {
        self.x1.lt(&self.x2) & self.y1.lt(&self.y2)
    }

    fn contains(&self, y: usize, x: usize) -> BoolExpr {
        self.x1.le(x as i32) & self.x2.gt(x as i32) & self.y1.le(y as i32) & self.y2.gt(y as i32)
    }

    fn has_area(&self, n: i32, h: usize, w: usize) -> BoolExpr {
        let width = &self.x2 - &self.x1;
        let height = &self.y2 - &self.y1;
        let mut sizes = vec![];
        for dx in 1..=n.min(w as i32) {
            if n % dx == 0 && n / dx <= h as i32 {
                sizes.push(width.eq(dx) & height.eq(n / dx));
            }
        }
        any(sizes)
    }
}

fn constrain_shape(solver: &mut Solver, shape: Option<Shape>, a: &Rectangle, b: &Rectangle) {
    let mode = solver.int_var(Shape::U as i32, Shape::T as i32);
    if let Some(shape) = shape {
        solver.add_expr(mode.eq(shape as i32));
    }
    solver.add_expr(a.nonempty());
    solver.add_expr(mode.ne(Shape::O as i32).imp(b.nonempty()));
    solver.add_expr(
        mode.eq(Shape::O as i32)
            .imp(b.x1.eq(0) & b.x2.eq(0) & b.y1.eq(0) & b.y2.eq(0)),
    );

    // Along the shared side, both ends of B must lie strictly inside A.
    let inside_x = a.x1.lt(&b.x1) & b.x2.lt(&a.x2);
    let inside_y = a.y1.lt(&b.y1) & b.y2.lt(&a.y2);
    let notch_x = (a.x1.eq(&b.x1) & b.x2.lt(&a.x2)) | (a.x1.lt(&b.x1) & b.x2.eq(&a.x2));
    let notch_y = (a.y1.eq(&b.y1) & b.y2.lt(&a.y2)) | (a.y1.lt(&b.y1) & b.y2.eq(&a.y2));
    solver.add_expr(
        mode.eq(Shape::U as i32)
            .imp((&inside_x & notch_y) | (&inside_y & notch_x)),
    );

    let adjacent_x = a.x2.eq(&b.x1) | b.x2.eq(&a.x1);
    let adjacent_y = a.y2.eq(&b.y1) | b.y2.eq(&a.y1);
    solver.add_expr(
        mode.eq(Shape::T as i32)
            .imp((inside_x & adjacent_y) | (inside_y & adjacent_x)),
    );
}

pub fn solve_uto(clues: &[Vec<UtoCell>]) -> Option<graph::BoolInnerGridEdgesIrrefutableFacts> {
    let (h, w) = util::infer_shape(clues);

    let mut regions = vec![];
    for y in 0..h {
        for x in 0..w {
            if let UtoCell::Clue { shape, areas } = clues[y][x] {
                regions.push((y, x, shape, areas));
            }
        }
    }
    if regions.is_empty() {
        return None;
    }

    let mut solver = Solver::new();
    let edges = graph::BoolInnerGridEdges::new(&mut solver, (h, w));
    solver.add_answer_key_bool(&edges.horizontal);
    solver.add_answer_key_bool(&edges.vertical);

    let mut ranges = vec![vec![(0, regions.len() as i32 - 1); w]; h];
    for y in 0..h {
        for x in 0..w {
            if clues[y][x] == UtoCell::Unused {
                ranges[y][x] = (-1, -1);
            }
        }
    }
    let group_id = solver.int_var_2d_from_ranges((h, w), &ranges);
    solver.add_expr(
        edges.horizontal.iff(
            group_id
                .slice((..(h - 1), ..))
                .ne(group_id.slice((1.., ..))),
        ),
    );
    solver.add_expr(
        edges.vertical.iff(
            group_id
                .slice((.., ..(w - 1)))
                .ne(group_id.slice((.., 1..))),
        ),
    );

    for (i, (cy, cx, shape, areas)) in regions.into_iter().enumerate() {
        solver.add_expr(group_id.at((cy, cx)).eq(i as i32));
        let a = Rectangle::new(&mut solver, h, w);
        let b = Rectangle::new(&mut solver, h, w);
        constrain_shape(&mut solver, shape, &a, &b);

        // The clue numbers are unordered, even when only one is given.
        match areas {
            [Some(m), Some(n)] => solver.add_expr(
                (a.has_area(m, h, w) & b.has_area(n, h, w))
                    | (a.has_area(n, h, w) & b.has_area(m, h, w)),
            ),
            [Some(n), None] | [None, Some(n)] => {
                solver.add_expr(a.has_area(n, h, w) | b.has_area(n, h, w));
            }
            [None, None] => (),
        }

        for y in 0..h {
            for x in 0..w {
                solver.add_expr(
                    group_id
                        .at((y, x))
                        .eq(i as i32)
                        .iff(a.contains(y, x) ^ b.contains(y, x)),
                );
            }
        }
    }

    solver.irrefutable_facts().map(|f| f.get(&edges))
}

type Problem = Vec<Vec<UtoCell>>;

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    // pzprxs encodes all square types first, then two number slots per cell.
    let types = ContextBasedGrid::new(Choice::new(vec![
        Box::new(NumSpaces::new(4, 2)),
        Box::new(Spaces::new(None, 'g')),
        Box::new(Dict::new(None, ".")),
    ]));
    let numbers = SizeMapper::new(
        ContextBasedGrid::new(Choice::new(vec![
            Box::new(Optionalize::new(HexInt)),
            Box::new(Dict::new(Some(-1), ".")),
            Box::new(Spaces::new(None, 'g')),
        ])),
        |h, w| (h, w * 2),
    );
    let (types, numbers) = url_to_problem(Size::new(Tuple2::new(types, numbers)), &["uto"], url)?;
    if types.first()?.is_empty() {
        return None;
    }
    let mut problem = vec![];
    for (types, numbers) in types.into_iter().zip(numbers) {
        let mut row = vec![];
        for (kind, pair) in types.into_iter().zip(numbers.chunks_exact(2)) {
            let shape = match kind.unwrap_or(0) {
                0 if pair == [None, None] => {
                    row.push(UtoCell::Empty);
                    continue;
                }
                0 => None,
                1 => Some(Shape::U),
                2 => Some(Shape::O),
                3 => Some(Shape::T),
                4 => {
                    row.push(UtoCell::Unused);
                    continue;
                }
                _ => return None,
            };
            let areas = [pair[0], pair[1]].map(|n| n.filter(|&v| v != -1));
            row.push(UtoCell::Clue { shape, areas });
        }
        problem.push(row);
    }
    Some(problem)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/101232
        let mut problem = vec![vec![UtoCell::Empty; 6]; 6];
        problem[0][3] = UtoCell::Clue {
            shape: Some(Shape::T),
            areas: [Some(4), Some(1)],
        };
        problem[1][2] = UtoCell::Clue {
            shape: Some(Shape::U),
            areas: [Some(9), Some(1)],
        };
        problem[1][5] = UtoCell::Clue {
            shape: Some(Shape::U),
            areas: [None, None],
        };
        problem[2][4] = UtoCell::Clue {
            shape: Some(Shape::O),
            areas: [None, None],
        };
        problem[3][1] = UtoCell::Clue {
            shape: Some(Shape::O),
            areas: [Some(3), None],
        };
        problem[4][0] = UtoCell::Clue {
            shape: None,
            areas: [Some(3), None],
        };
        problem[4][3] = UtoCell::Clue {
            shape: Some(Shape::O),
            areas: [Some(3), None],
        };
        problem[5][2] = UtoCell::Clue {
            shape: Some(Shape::T),
            areas: [Some(5), Some(2)],
        };

        problem
    }

    #[test]
    fn test_uto_problem() {
        let clues = problem_for_tests();
        let ans = solve_uto(&clues);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = graph::BoolInnerGridEdgesIrrefutableFacts {
            horizontal: crate::util::tests::to_option_bool_2d([
                [0, 0, 0, 0, 1, 0],
                [0, 1, 0, 0, 1, 0],
                [1, 0, 1, 0, 1, 0],
                [0, 0, 0, 1, 1, 1],
                [0, 1, 0, 1, 1, 1],
            ]),
            vertical: crate::util::tests::to_option_bool_2d([
                [0, 0, 1, 1, 0],
                [0, 0, 1, 0, 1],
                [1, 1, 1, 1, 1],
                [1, 1, 1, 1, 0],
                [1, 1, 1, 0, 0],
                [1, 0, 0, 0, 0],
            ]),
        };
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_uto_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?uto/6/6/idhbbhcckchdgl41n91z3o3k3o52l";
        assert_eq!(deserialize_problem(url), Some(problem));
    }
}
