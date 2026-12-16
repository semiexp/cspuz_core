use super::tapa;
use cspuz_rs::complex_constraints::japanese;
use cspuz_rs::graph;
use cspuz_rs::serializer::{strip_prefix, Combinator, Context, Rooms};
use cspuz_rs::solver::{count_true, IntVarArray1D, Solver};

#[derive(Debug, PartialEq, Eq)]
pub struct Problem {
    pub k: i32,
    pub borders: graph::BoolInnerGridEdgesModel,
    pub tapa_clues: tapa::Problem,
    pub given_numbers: Vec<Vec<Option<i32>>>,
    // Sums are in reading order. An empty list means no clue.
    pub sums_up: Vec<Vec<i32>>,
    pub sums_left: Vec<Vec<i32>>,
    pub visible_down: Vec<Option<i32>>,
    pub visible_right: Vec<Option<i32>>,
}

fn add_numbers(solver: &mut Solver, cells: &IntVarArray1D, k: i32) {
    for n in 1..=k {
        solver.add_expr(cells.eq(n).count_true().eq(1));
    }
    solver.add_expr(cells.ne(0).count_true().eq(k));
}

fn add_line(solver: &mut Solver, line: IntVarArray1D, k: i32, sums: &[i32], sight: Option<i32>) {
    add_numbers(solver, &line, k);
    if !sums.is_empty() {
        let groups = japanese(solver, line.ne(0), &vec![false; sums.len()]);
        for (i, &clue) in sums.iter().enumerate() {
            let sum = groups.eq(i as i32).ite(&line, 0).sum();
            solver.add_expr(match clue {
                -2 => sum.lt(10),              // ?
                -3 => sum.ge(10) & sum.le(99), // ??
                _ => sum.eq(clue),
            });
        }
    }
    if let Some(n) = sight {
        let mut visible = vec![];
        for i in 0..line.len() {
            let height = line.at(i);
            visible.push(height.gt(0) & line.slice(i + 1..).lt(height).all());
        }
        solver.add_expr(count_true(visible).eq(n));
    }
}

/// A zero in the answer denotes a cell without a number, including gray cells.
pub fn solve_jatahoku(problem: &Problem) -> Option<Vec<Vec<Option<i32>>>> {
    let (h, w) = problem.borders.base_shape();
    let k = problem.k;
    if h != w || k < 1 || k as usize > h {
        return None;
    }
    let mut solver = Solver::new();
    let num = &solver.int_var_2d((h, w), 0, k);
    solver.add_answer_key_int(num);
    tapa::add_constraints(&mut solver, &num.ne(0), &problem.tapa_clues);

    for y in 0..h {
        for x in 0..w {
            if let Some(n) = problem.given_numbers[y][x] {
                solver.add_expr(num.at((y, x)).eq(n));
            }
        }
        add_line(
            &mut solver,
            num.slice_fixed_y((y, ..)),
            k,
            &problem.sums_left[y],
            problem.visible_right[y],
        );
    }
    for x in 0..w {
        add_line(
            &mut solver,
            num.slice_fixed_x((.., x)),
            k,
            &problem.sums_up[x],
            problem.visible_down[x],
        );
    }
    for room in graph::borders_to_rooms(&problem.borders) {
        // pzprxs allows gray clue cells to be enclosed on their own.
        if room
            .iter()
            .any(|&(y, x)| problem.tapa_clues[y][x].is_none())
        {
            add_numbers(&mut solver, &num.select(&room), k);
        }
    }

    solver.irrefutable_facts().map(|f| f.get(num))
}

// Both cell arrays use base-36 blank runs (z..._) and numbers (n..._).
// The single-byte q and r outside clues have no trailing underscore.
fn decode_slots(input: &str, len: usize) -> Option<Vec<&str>> {
    let mut slots = vec![""; len];
    let Some(mut rest) = input.strip_prefix('v') else {
        // Legacy URLs use one dot-separated token per slot.
        for (i, token) in input.split('.').enumerate() {
            *slots.get_mut(i)? = token;
        }
        return Some(slots);
    };
    let mut pos = 0;
    while !rest.is_empty() {
        let (token, next) = if rest.starts_with(['q', 'r']) {
            rest.split_at(1)
        } else {
            rest.split_once('_').unwrap_or((rest, ""))
        };
        rest = next;
        if let Some(value) = token.strip_prefix('z') {
            let count = usize::from_str_radix(value, 36).ok()?;
            if count > len - pos {
                return None;
            }
            pos += count;
        } else {
            *slots.get_mut(pos)? = token;
            pos += 1;
        }
    }
    Some(slots)
}

fn decode_number(token: &str) -> Option<i32> {
    let n = i32::from_str_radix(token.strip_prefix('n')?, 36).ok()?;
    (n > 0).then_some(n)
}

fn decode_tapa(token: &str) -> Option<[i32; 4]> {
    let digits = token
        .strip_prefix('g')
        .or_else(|| token.strip_prefix('t'))?;
    let mut clue = [-1; 4];
    for (i, digit) in digits.bytes().filter(|&c| c != b'_').enumerate() {
        *clue.get_mut(i)? = match digit {
            b'x' => -2,
            b'0'..=b'8' => (digit - b'0') as i32,
            _ => return None,
        };
    }
    if clue[0] == -1 || (clue[1] != -1 && (clue.contains(&0) || clue.contains(&8))) {
        return None;
    }
    Some(clue)
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    let mut parts = strip_prefix(url)?.strip_prefix("jatahoku/")?.split('/');
    let w = parts.next()?.parse::<usize>().ok()?;
    let h = parts.next()?.parse::<usize>().ok()?;
    let k = parts.next()?.parse::<i32>().ok()?;
    if w == 0 || h == 0 || k < 1 || k as usize > w.min(h) {
        return None;
    }
    let size = w.checked_mul(h)?;
    let edges = parts.next()?;
    if edges.len() != (size - h).div_ceil(5) + (size - w).div_ceil(5) {
        return None;
    }
    let (_, mut borders) = Rooms.deserialize(&Context::sized(h, w), edges.as_bytes())?;
    let mut tapa_clues = vec![vec![None; w]; h];
    let mut given_numbers = vec![vec![None; w]; h];
    for (i, token) in decode_slots(parts.next()?, size)?.into_iter().enumerate() {
        if token.is_empty() {
            continue;
        }
        if token.starts_with('n') {
            given_numbers[i / w][i % w] = Some(decode_number(token).filter(|&n| n <= k)?);
        } else {
            tapa_clues[i / w][i % w] = Some(decode_tapa(token)?);
        }
    }

    let top = h.div_ceil(2) * w;
    let left = w.div_ceil(2) * h;
    let mut outside = vec![];
    for token in decode_slots(parts.next()?, top + left + w + h)? {
        outside.push(match token {
            "" => None,
            "q" => Some(-2),
            "r" | "qq" => Some(-3),
            _ => Some(decode_number(token)?),
        });
    }
    // Top and left slots are stored starting at the edge of the board.
    let read_sums = |slots: &[Option<i32>], len| {
        slots
            .chunks(len)
            .map(|group| group.iter().rev().flatten().copied().collect())
            .collect()
    };
    let (up, rest) = outside.split_at(top);
    let (left, rest) = rest.split_at(left);
    let (down, right) = rest.split_at(w);
    let read_sight = |slots: &[Option<i32>]| slots.iter().map(|n| n.filter(|&x| x >= 0)).collect();
    Some(Problem {
        k,
        borders: borders.pop()?,
        tapa_clues,
        given_numbers,
        sums_up: read_sums(up, h.div_ceil(2)),
        sums_left: read_sums(left, w.div_ceil(2)),
        visible_down: read_sight(down),
        visible_right: read_sight(right),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::tests::{to_bool_2d, to_option_2d};

    // puzsq example problem https://puzsq.logicpuzzle.app/puzzle/180873
    const URL: &str = "https://pzprxs.vercel.app/p?jatahoku/6/6/4/4444440fo3u0/vz8_g7_zi_g15_z8_/vz6_n4_n2_n4_n2_n8_zd_n1_n9_zc_n3_n3_z5_n3_z2_/";

    #[test]
    fn test_jatahoku_deserialize() {
        let problem = deserialize_problem(URL).unwrap();
        assert_eq!(problem.k, 4);
        assert_eq!(problem.borders.vertical, to_bool_2d([[0, 0, 1, 0, 0]; 6]));
        assert_eq!(
            problem.borders.horizontal,
            to_bool_2d([[0; 6], [1; 6], [0; 6], [1; 6], [0; 6]])
        );
        let mut clues = vec![vec![None; 6]; 6];
        clues[1][2] = Some([7, -1, -1, -1]);
        clues[4][3] = Some([1, 5, -1, -1]);
        assert_eq!(problem.tapa_clues, clues);
        assert_eq!(problem.given_numbers, vec![vec![None; 6]; 6]);
        assert_eq!(
            problem.sums_up,
            [vec![], vec![], vec![4, 2, 4], vec![8, 2], vec![], vec![]]
        );
        assert_eq!(
            problem.sums_left,
            [vec![], vec![], vec![9, 1], vec![], vec![], vec![]]
        );
        assert_eq!(
            problem.visible_down,
            [None, None, Some(3), Some(3), None, None]
        );
        assert_eq!(
            problem.visible_right,
            [None, None, None, Some(3), None, None]
        );
    }

    #[test]
    fn test_jatahoku_problem() {
        let problem = deserialize_problem(URL).unwrap();
        let expected = to_option_2d([
            [3, 1, 4, 0, 2, 0],
            [0, 2, 0, 1, 4, 3],
            [0, 3, 2, 4, 0, 1],
            [1, 4, 0, 3, 0, 2],
            [2, 0, 3, 0, 1, 4],
            [4, 0, 1, 2, 3, 0],
        ]);
        assert_eq!(solve_jatahoku(&problem), Some(expected));
    }

    #[test]
    fn test_jatahoku_additional_clues() {
        // The second column has a single run summing to 10. The third row has two single-digit sums.
        let url = URL
            .replace("vz8_g7_", "vn3_z7_g7_")
            .replace("g15_", "g51_")
            .replace("vz6_n4_", "vz3_rz2_n4_")
            .replace("n1_n9_", "qq");
        let mut problem = deserialize_problem(&url).unwrap();
        assert_eq!(problem.given_numbers[0][0], Some(3));
        assert_eq!(problem.sums_up[1], [-3]);
        assert_eq!(problem.sums_left[2], [-2, -2]);
        // The empty cell at the right end of the last row is not visible.
        problem.visible_right[5] = Some(2);
        assert!(solve_jatahoku(&problem).is_some());
        problem.sums_up[1] = vec![-2];
        assert!(solve_jatahoku(&problem).is_none());
    }

    #[test]
    fn test_jatahoku_invalid_url() {
        for url in [
            URL.replace("vz8_", "vz11_"),
            URL.replace("g7_", "g9_"),
            URL.replace("g15_", "g11111_"),
            URL.replace("444444", "44444"),
        ] {
            assert!(deserialize_problem(&url).is_none());
        }
    }
}
