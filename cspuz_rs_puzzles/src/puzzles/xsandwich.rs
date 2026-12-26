use crate::penpa_editor::{decode_penpa_editor_url, Item, PenpaEditorPuzzle};
use cspuz_rs::solver::{sum, IntExpr, IntVarArray1D, Solver};

fn sandwich_sum(line: &IntVarArray1D) -> IntExpr {
    let first = line.at(0);
    let mut terms = vec![];
    for i in 1..line.len() - 1 {
        let inside = line.slice(i + 1..).eq(&first).any();
        terms.push(inside.ite(line.at(i), 0));
    }
    sum(terms)
}

pub fn solve_xsandwich(
    clues_up: &[Option<i32>],
    clues_down: &[Option<i32>],
    clues_left: &[Option<i32>],
    clues_right: &[Option<i32>],
    cells: &Option<Vec<Vec<Option<i32>>>>,
) -> Option<Vec<Vec<Option<i32>>>> {
    let size = clues_left.len();
    if size < 2
        || size % 2 != 0
        || size != clues_up.len()
        || size != clues_down.len()
        || size != clues_right.len()
    {
        return None;
    }

    let mut solver = Solver::new();
    let max_num = (size / 2) as i32;
    let num = &solver.int_var_2d((size, size), 1, max_num);
    solver.add_answer_key_int(num);

    if let Some(cells) = cells {
        for y in 0..size {
            for x in 0..size {
                if let Some(n) = cells[y][x] {
                    if n > 0 {
                        solver.add_expr(num.at((y, x)).eq(n));
                    }
                }
            }
        }
    }

    let mut add_constraints = |line: IntVarArray1D, front: Option<i32>, back: Option<i32>| {
        for n in 1..=max_num {
            solver.add_expr(line.eq(n).count_true().eq(2));
        }
        if let Some(n) = front {
            solver.add_expr(sandwich_sum(&line).eq(n));
        }
        if let Some(n) = back {
            solver.add_expr(sandwich_sum(&line.reverse()).eq(n));
        }
    };

    for i in 0..size {
        add_constraints(num.slice_fixed_y((i, ..)), clues_left[i], clues_right[i]);
        add_constraints(num.slice_fixed_x((.., i)), clues_up[i], clues_down[i]);
    }

    solver.irrefutable_facts().map(|f| f.get(num))
}

pub type Problem = (
    (
        Vec<Option<i32>>,
        Vec<Option<i32>>,
        Vec<Option<i32>>,
        Vec<Option<i32>>,
    ),
    Option<Vec<Vec<Option<i32>>>>,
);

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    let PenpaEditorPuzzle::Square(grid) = decode_penpa_editor_url(url).ok()? else {
        return None;
    };
    if grid.height() != grid.width() || grid.height() < 4 {
        return None;
    }

    // The outermost row and column on each side contain the clues.
    let size = grid.height() - 2;
    let mut clues_up = vec![None; size];
    let mut clues_down = vec![None; size];
    let mut clues_left = vec![None; size];
    let mut clues_right = vec![None; size];
    let mut cells = None;

    let read_number = |y, x| {
        for item in grid.get_cell(y, x) {
            if let Item::Text(text) = item {
                return Some(Some(text.text.parse::<i32>().ok()?));
            }
        }
        Some(None)
    };

    for i in 0..size {
        clues_up[i] = read_number(0, i + 1)?;
        clues_down[i] = read_number(size + 1, i + 1)?;
        clues_left[i] = read_number(i + 1, 0)?;
        clues_right[i] = read_number(i + 1, size + 1)?;
    }
    for y in 0..size {
        for x in 0..size {
            if let Some(n) = read_number(y + 1, x + 1)? {
                let cells = cells.get_or_insert_with(|| vec![vec![None; size]; size]);
                cells[y][x] = Some(n);
            }
        }
    }

    Some(((clues_up, clues_down, clues_left, clues_right), cells))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem_for_tests() -> Problem {
        // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/180548
        (
            (
                vec![Some(1), Some(4), None, None, None, Some(0)],
                vec![Some(0), None, Some(0), Some(0), None, None],
                vec![Some(6), Some(10), None, None, Some(0), None],
                vec![Some(0), None, None, Some(4), None, None],
            ),
            None,
        )
    }

    #[test]
    fn test_xsandwich_problem() {
        let ((clues_up, clues_down, clues_left, clues_right), cells) = problem_for_tests();
        let ans =
            solve_xsandwich(&clues_up, &clues_down, &clues_left, &clues_right, &cells).unwrap();
        let expected = crate::util::tests::to_option_2d([
            [2, 3, 3, 2, 1, 1],
            [1, 2, 2, 3, 3, 1],
            [2, 1, 2, 3, 1, 3],
            [1, 1, 3, 2, 2, 3],
            [3, 3, 1, 1, 2, 2],
            [3, 2, 1, 1, 3, 2],
        ]);
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_xsandwich_serializer() {
        let url = "https://opt-pan.github.io/penpa-edit/#m=solve&p=vZRJb9swEIXv+hUFzzxo8SLz5qZ1L6m7uQgCQjBkW4mFyGZKSU1Aw/ntmRkplSgphwZoQWjw/HEbkvOc/ypjnfAQWhByl3vQgpFPn+/O6HPrtkqLLBHv+Lws9kqD4PzLYsFv4ixPHIkzoUWOZD7j9HksejLLJwmC+5FzMt/FyayFjM7c/Gxk2Mgf4gRxKU7MnzJBEz1aBxYMEYwaEPgI3BagEZMGjMadEWOXFm2R0OusGk46czyPhlgk6JGRReAMHp3kmuKCok9xBQflJqD4gaJLcUzxksZ8pHhF8YLiiOKExkzxqhxHBrPqxqlN367hxeBtWK6ydV7qm3ibMEFvyokdy8Mm0UwUuqxJptR9lh7tYentUelksAthsrsdGr9ReoeLtzoe4iyzQFWiFtqmepvZqNCp9TvWWj1Y5BAXewts4gIKOt+n9/ZKybGwEyhiO8X4Lu7sdmjOfHbYI6NPgoUm3IcLPpmZMHNuPkGRtMzBzTco/c/CLLHyJYPyoRqoDYOF8EdeUT+qi9oXLuhlrUFeg6zuZX1Zka9CmhVnuM97mo2SHdRvSJWm0e+tOmzgMJK1rqPqycuduitfbIhFPX893aBJF2WVLqqBdPEU/zjdWXSuHsL9q7+d/2Dcx9prSg/aDfCL42w6aK2a99wFvOcj3LBvJaADbgLaNRSgvqcA9mwF7BVn4apdc2FWXX/hVj2L4VZtl8nIeQY=&a=RZDbCcUwDEN36bc/4vg9S+n+azRXulAoHCz5BNP7fuT7Ll1L9iWHKgruP00MdPQ2gC+krsRmaFDcgeBDwS6McAgRRGIl2SW9DE6JlSyGjakCU9GrYtgQipc1L2t2Ta8HwixCsTm8bOas/P7C8wI=";
        assert_eq!(deserialize_problem(url).unwrap(), problem_for_tests());
    }
}
