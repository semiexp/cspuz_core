#[cfg(test)]
use std::ops::Index;

use crate::util::Grid;
use cspuz_rs::graph;
use cspuz_rs::serializer::{
    problem_to_url_with_context_pzprxs, url_to_problem, Choice, Combinator, Context, Dict, HexInt,
    Optionalize, RoomsWithValues, Size, Spaces,
};
use cspuz_rs::solver::{any, count_true, BoolExpr, Solver, FALSE};

use cspuz_core::custom_constraints::SimpleCustomConstraint;

/// For each translation t and cell c: an upper bound of the size of a city containing c whose twin is the city
/// moved by t (0 if there is no such city).  The city lies in A = {c in its room : c + t in one room Q}, is
/// connected there, and has at most one cell on each line {c + m t}; and the part of A around c must touch
/// its own copy moved by t.
fn translation_line_cap(
    h: usize,
    w: usize,
    room_of: &[Vec<usize>],
) -> std::collections::BTreeMap<(i32, i32), Vec<Vec<i32>>> {
    let mut line_cap = std::collections::BTreeMap::new();
    let hi = h as i32;
    let wi = w as i32;
    let inb = |y: i32, x: i32| 0 <= y && y < hi && 0 <= x && x < wi;
    for ty in (1 - hi)..hi {
        for tx in (1 - wi)..wi {
            if (ty, tx) == (0, 0) {
                continue;
            }
            let mut cap = vec![vec![0i32; w]; h];
            let mut seen = vec![vec![false; w]; h];
            for y in 0..h {
                for x in 0..w {
                    if seen[y][x] || !inb(y as i32 + ty, x as i32 + tx) {
                        continue;
                    }
                    let r = room_of[y][x];
                    let q = room_of[(y as i32 + ty) as usize][(x as i32 + tx) as usize];
                    let mut comp = vec![(y, x)];
                    seen[y][x] = true;
                    let mut k = 0;
                    while k < comp.len() {
                        let (cy, cx) = comp[k];
                        k += 1;
                        for (dy, dx) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                            let (ny, nx) = (cy as i32 + dy, cx as i32 + dx);
                            if !inb(ny, nx) || !inb(ny + ty, nx + tx) {
                                continue;
                            }
                            let (nyu, nxu) = (ny as usize, nx as usize);
                            if seen[nyu][nxu]
                                || room_of[nyu][nxu] != r
                                || room_of[(ny + ty) as usize][(nx + tx) as usize] != q
                            {
                                continue;
                            }
                            seen[nyu][nxu] = true;
                            comp.push((nyu, nxu));
                        }
                    }
                    let mut reps = std::collections::BTreeSet::new();
                    for &(cy, cx) in &comp {
                        let (mut ry, mut rx) = (cy as i32, cx as i32);
                        while inb(ry - ty, rx - tx) {
                            ry -= ty;
                            rx -= tx;
                        }
                        reps.insert((ry, rx));
                    }
                    // S is in comp and S + t is in comp + t: they can touch only if comp and comp + t do
                    let in_comp: std::collections::BTreeSet<(i32, i32)> = comp
                        .iter()
                        .map(|&(cy, cx)| (cy as i32, cx as i32))
                        .collect();
                    let touches = comp.iter().any(|&(cy, cx)| {
                        [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)]
                            .iter()
                            .any(|&(dy, dx)| {
                                in_comp.contains(&(cy as i32 + dy - ty, cx as i32 + dx - tx))
                            })
                    });
                    let value = if touches { reps.len() as i32 } else { 0 };
                    for &(cy, cx) in &comp {
                        cap[cy][cx] = value;
                    }
                }
            }
            line_cap.insert((ty, tx), cap);
        }
    }
    line_cap
}

pub fn solve_sendai(
    borders: &graph::InnerGridEdges<Vec<Vec<bool>>>,
    clues: &[Option<i32>],
) -> Option<graph::BoolInnerGridEdgesIrrefutableFacts> {
    let (solver, is_border) = build_solver(
        borders,
        clues,
        #[cfg(test)]
        true,
    )?;
    solver.irrefutable_facts().map(|f| f.get(&is_border))
}

fn build_solver(
    borders: &graph::InnerGridEdges<Vec<Vec<bool>>>,
    clues: &[Option<i32>],
    #[cfg(test)] redundant: bool,
) -> Option<(Solver<'static>, graph::BoolInnerGridEdges)> {
    let (h, w) = borders.base_shape();

    let mut solver = Solver::new();
    let is_border = graph::BoolInnerGridEdges::new(&mut solver, (h, w));
    solver.add_answer_key_bool(&is_border.horizontal);
    solver.add_answer_key_bool(&is_border.vertical);

    for y in 0..h {
        for x in 0..w {
            if y < h - 1 && borders.horizontal[y][x] {
                solver.add_expr(is_border.horizontal.at((y, x)));
            }
            if x < w - 1 && borders.vertical[y][x] {
                solver.add_expr(is_border.vertical.at((y, x)));
            }
        }
    }

    let edges_flat = is_border
        .vertical
        .clone()
        .into_iter()
        .chain(is_border.horizontal.clone())
        .collect::<Vec<_>>();
    // TODO: ReasonVerifier is enabled in production as well to catch bugs
    let shape_constraint = Box::new(crate::util::ReasonVerifier::new(
        SendaiShapeConstraint::new(h, w),
        SendaiShapeConstraint::new(h, w),
    ));
    #[cfg(test)]
    if redundant {
        solver.add_custom_constraint(shape_constraint, edges_flat);
    } else {
        solver.add_custom_constraint(
            Box::new(OriginalShapeConstraint {
                board: BoardManager::new(h, w),
            }),
            edges_flat,
        );
    }
    #[cfg(not(test))]
    solver.add_custom_constraint(shape_constraint, edges_flat);

    let room_partition = graph::borders_to_room_partition(borders);
    let rooms = &room_partition.rooms;
    let idx_in_room = &room_partition.index_in_room;
    for (room_id, room) in rooms.iter().enumerate() {
        if let Some(clue) = clues[room_id] {
            if clue == -1 {
                // no constraint for this room
                continue;
            }

            if clue > room.len() as i32 {
                // impossible to satisfy the clue
                return None;
            }

            let num_vertices = room.len();
            let mut edges = vec![];
            let mut edge_values = vec![];
            for &(y, x) in room {
                if y + 1 < h && !borders.horizontal[y][x] {
                    edges.push((idx_in_room[y][x], idx_in_room[y + 1][x]));
                    edge_values.push(is_border.horizontal.at((y, x)).clone());
                }
                if x + 1 < w && !borders.vertical[y][x] {
                    edges.push((idx_in_room[y][x], idx_in_room[y][x + 1]));
                    edge_values.push(is_border.vertical.at((y, x)).clone());
                }
            }

            #[cfg(not(test))]
            {
                let constraint = CityCountConstraint::new(num_vertices, edges, clue as usize);
                solver.add_custom_constraint(Box::new(constraint), edge_values);
            }
            #[cfg(test)]
            {
                let constraint =
                    CityCountConstraint::new(num_vertices, edges.clone(), clue as usize);
                let cloned_constraint =
                    CityCountConstraint::new(num_vertices, edges, clue as usize);

                solver.add_custom_constraint(
                    Box::new(crate::util::ReasonVerifier::new(
                        constraint,
                        cloned_constraint,
                    )),
                    edge_values,
                );
            }
        }
    }
    #[cfg(test)]
    if !redundant {
        return Some((solver, is_border));
    }

    // wall between cell (y, x) and its neighbor in direction d (0: up, 1: down, 2: left, 3: right).
    // None means the outer frame, which is always a wall.
    let wall = |y: usize, x: usize, d: usize| -> Option<BoolExpr> {
        match d {
            0 => (y > 0).then(|| is_border.horizontal.at((y - 1, x)).expr()),
            1 => (y + 1 < h).then(|| is_border.horizontal.at((y, x)).expr()),
            2 => (x > 0).then(|| is_border.vertical.at((y, x - 1)).expr()),
            _ => (x + 1 < w).then(|| is_border.vertical.at((y, x)).expr()),
        }
    };
    const DY: [i32; 4] = [-1, 1, 0, 0];
    const DX: [i32; 4] = [0, 0, -1, 1];

    // upper bound of the size of a city, per room.
    // A city of size s needs a twin of the same size, which lies
    // in the same room (2s <= cells - (clue - 2), impossible if clue = 1) or in a room sharing an edge.
    let room_of = &room_partition.room_id;
    let mut max_size: Vec<i32> = rooms
        .iter()
        .enumerate()
        .map(|(i, room)| match clues[i] {
            Some(c) if c >= 1 => room.len() as i32 - (c - 1),
            _ => room.len() as i32,
        })
        .collect();
    let mut adj = vec![std::collections::BTreeSet::new(); rooms.len()];
    for y in 0..h {
        for x in 0..w {
            if y + 1 < h && room_of[y][x] != room_of[y + 1][x] {
                adj[room_of[y][x]].insert(room_of[y + 1][x]);
                adj[room_of[y + 1][x]].insert(room_of[y][x]);
            }
            if x + 1 < w && room_of[y][x] != room_of[y][x + 1] {
                adj[room_of[y][x]].insert(room_of[y][x + 1]);
                adj[room_of[y][x + 1]].insert(room_of[y][x]);
            }
        }
    }
    {
        let inside: Vec<i32> = rooms
            .iter()
            .enumerate()
            .map(|(i, room)| match clues[i] {
                Some(c) if c >= 2 => (room.len() as i32 - (c - 2)) / 2,
                Some(c) if c == 1 => 0,
                _ => room.len() as i32 / 2,
            })
            .collect();
        loop {
            let mut updated = false;
            for i in 0..rooms.len() {
                let outside = adj[i].iter().map(|&j| max_size[j]).max().unwrap_or(0);
                let b = max_size[i].min(inside[i].max(outside));
                if b < max_size[i] {
                    max_size[i] = b;
                    updated = true;
                }
            }
            if !updated {
                break;
            }
        }
    }

    {
        // Euler's formula on the lines of a room (its boundary included):
        //   cities - 1 = islands - merges + (T-junctions) / 2 + (crossings),
        // where a junction on the boundary counts each attached inner line as 1/2, "islands" are the groups of
        // lines not connected to the boundary and "merges" (<= boundary components - 1) are the boundary
        // components joined by lines.  Hence  sum(gain) <= 2 (clue - 1 + boundary components - 1).
        let hi = h as i32;
        let wi = w as i32;
        for (room_id, _room) in rooms.iter().enumerate() {
            let clue = match clues[room_id] {
                Some(c) if c >= 1 => c,
                _ => continue,
            };
            let in_room = |y: i32, x: i32| {
                0 <= y && y < hi && 0 <= x && x < wi && room_of[y as usize][x as usize] == room_id
            };
            let mut terms: Vec<BoolExpr> = vec![];
            let mut bterms: Vec<BoolExpr> = vec![];
            let mut uf = UnionFind::new((h + 1) * (w + 1));
            let mut on_boundary = vec![false; (h + 1) * (w + 1)];
            for vy in 0..=hi {
                for vx in 0..=wi {
                    // cells around the vertex: NW, NE, SW, SE
                    let c = [
                        in_room(vy - 1, vx - 1),
                        in_room(vy - 1, vx),
                        in_room(vy, vx - 1),
                        in_room(vy, vx),
                    ];
                    if !c.iter().any(|&v| v) {
                        continue;
                    }
                    let vid = (vy as usize) * (w + 1) + vx as usize;
                    // (cell a, cell b, other end of the edge)
                    let edges = [
                        (0, 1, (vy - 1, vx)),
                        (2, 3, (vy + 1, vx)),
                        (0, 2, (vy, vx - 1)),
                        (1, 3, (vy, vx + 1)),
                    ];
                    let mut inner = vec![];
                    let mut deg0 = 0;
                    for (k, &(a, b, (oy, ox))) in edges.iter().enumerate() {
                        if c[a] != c[b] {
                            deg0 += 1;
                            on_boundary[vid] = true;
                            let oid = (oy as usize) * (w + 1) + ox as usize;
                            uf.unite(vid, oid);
                        } else if c[a] && c[b] {
                            let (y, x) = (vy as usize, vx as usize);
                            inner.push(match k {
                                0 => is_border.vertical.at((y - 1, x - 1)).expr(),
                                1 => is_border.vertical.at((y, x - 1)).expr(),
                                2 => is_border.horizontal.at((y - 1, x - 1)).expr(),
                                _ => is_border.horizontal.at((y - 1, x)).expr(),
                            });
                        }
                    }
                    if deg0 == 0 {
                        // inner vertex: 3 lines = one T-junction (gain 1), 4 lines = a crossing (gain 2)
                        let g1 = solver.bool_var().expr();
                        let g2 = solver.bool_var().expr();
                        solver.add_expr(g1.iff(count_true(inner.clone()).ge(3)));
                        solver.add_expr(g2.iff(count_true(inner.clone()).ge(4)));
                        terms.push(g1);
                        terms.push(g2);
                    } else {
                        bterms.extend(inner.clone());
                        terms.extend(inner);
                    }
                }
            }
            let mut roots = std::collections::BTreeSet::new();
            for v in 0..((h + 1) * (w + 1)) {
                if on_boundary[v] {
                    roots.insert(uf.find(v));
                }
            }
            let comps = roots.len() as i32;
            solver.add_expr(count_true(terms.clone()).le(2 * (clue - 1 + comps - 1)));
            if comps == 1 && rooms.len() == 1 {
                // the whole board is one room.  A city S around an island has a twin S + t in this room,
                // which also surrounds an island; each island holds at least two cities.  So islands need
                // clue >= 6, and with clue <= 7 the lines connected to the frame make exactly two faces
                // (S and S + t; a third one would need a twin of the shape of S), i.e. at most two lines
                // leave the frame.
                if clue <= 5 {
                    solver.add_expr(count_true(terms).ge(2 * (clue - 1)));
                } else if clue <= 7 {
                    solver.add_expr(count_true(terms.clone()).ge(2 * (clue - 1) - 4));
                    solver.add_expr(
                        count_true(terms)
                            .le(2 * (clue - 1) - 1)
                            .imp(count_true(bterms).le(2)),
                    );
                } else {
                    solver.add_expr(count_true(terms).ge(2 * (clue - 1) - 2 * ((clue - 2) / 2)));
                }
            } else if comps == 1 {
                // an island of lines holds at least two cities (a single enclosed city has no twin)
                solver.add_expr(count_true(terms).ge(2 * (clue - 1) - 2 * ((clue - 1) / 2)));
            }
        }
    }

    {
        // twin[(y, x)][t] : the city containing (y, x), translated by t, is also a city
        // (and |t|_1 <= size of the city, which holds for an adjacent twin).
        let mut twin: Vec<Vec<std::collections::BTreeMap<(i32, i32), BoolExpr>>> =
            vec![vec![std::collections::BTreeMap::new(); w]; h];
        // Prune translations whose connected overlap cannot contain a touching twin.
        let line_cap = translation_line_cap(h, w, room_of);
        for y in 0..h {
            for x in 0..w {
                for y2 in 0..h {
                    for x2 in 0..w {
                        if (y, x) == (y2, x2) {
                            continue;
                        }
                        let ty = y2 as i32 - y as i32;
                        let tx = x2 as i32 - x as i32;
                        let lim = max_size[room_of[y][x]].min(max_size[room_of[y2][x2]]);
                        if ty.abs() + tx.abs() > lim {
                            continue;
                        }
                        if ty.abs() + tx.abs() > line_cap[&(ty, tx)][y][x]
                            || ty.abs() + tx.abs() > line_cap[&(-ty, -tx)][y2][x2]
                        {
                            continue;
                        }
                        let v = match twin[y2][x2].get(&(-ty, -tx)) {
                            Some(v2) => v2.clone(),
                            _ => solver.bool_var().expr(),
                        };
                        twin[y][x].insert((ty, tx), v);
                    }
                }
                if twin[y][x].is_empty() {
                    solver.add_expr(FALSE);
                } else {
                    solver.add_expr(any(twin[y][x].values().cloned().collect::<Vec<_>>()));
                }
            }
        }
        for y in 0..h {
            for x in 0..w {
                for (&(ty, tx), v) in &twin[y][x] {
                    let y2 = (y as i32 + ty) as usize;
                    let x2 = (x as i32 + tx) as usize;
                    if (y2, x2) < (y, x) {
                        // the same variable: the clauses were added from the other side
                        continue;
                    }
                    for d in 0..4 {
                        let w1 = wall(y, x, d);
                        let w2 = wall(y2, x2, d);
                        match (&w1, &w2) {
                            (None, None) => (),
                            (None, Some(b)) => solver.add_expr(v.imp(b.clone())),
                            (Some(a), None) => solver.add_expr(v.imp(a.clone())),
                            (Some(a), Some(b)) => solver.add_expr(v.imp(a.iff(b.clone()))),
                        }
                        if let Some(a) = &w1 {
                            let ny = (y as i32 + DY[d]) as usize;
                            let nx = (x as i32 + DX[d]) as usize;
                            match twin[ny][nx].get(&(ty, tx)) {
                                Some(v2) => {
                                    solver.add_expr((v.clone() & !a.clone()).imp(v2.clone()))
                                }
                                None => solver.add_expr(v.imp(a.clone())),
                            }
                            if (DY[d], DX[d]) == (ty, tx) {
                                // the twin starts at the neighbor: they are different cities
                                solver.add_expr(v.imp(a.clone()));
                            }
                        }
                    }
                }
            }
        }
    }
    Some((solver, is_border))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Border {
    Undecided,
    Wall,
    Connected,
}

#[cfg(test)]
const NO_GROUP: usize = !0;

#[cfg(test)]
struct GroupInfo {
    group_id: Grid<usize>,
    groups_flat: Vec<(usize, usize)>,
    groups_offset: Vec<usize>,
}

#[cfg(test)]
impl GroupInfo {
    fn new(group_id: Grid<usize>) -> GroupInfo {
        let height = group_id.height();
        let width = group_id.width();

        let mut group_size = vec![];
        for y in 0..height {
            for x in 0..width {
                if group_id[(y, x)] == NO_GROUP {
                    continue;
                }

                while group_size.len() <= group_id[(y, x)] {
                    group_size.push(0);
                }

                group_size[group_id[(y, x)]] += 1;
            }
        }

        let mut groups_offset = vec![0];
        for i in 0..group_size.len() {
            groups_offset.push(groups_offset[i] + group_size[i]);
        }

        let mut groups_flat = vec![(0, 0); groups_offset[group_size.len()]];
        let mut cur_pos = groups_offset.clone();

        for y in 0..height {
            for x in 0..width {
                let id = group_id[(y, x)];
                if id == NO_GROUP {
                    continue;
                }

                groups_flat[cur_pos[id]] = (y, x);
                cur_pos[id] += 1;
            }
        }

        GroupInfo {
            group_id,
            groups_flat,
            groups_offset,
        }
    }

    fn num_groups(&self) -> usize {
        self.groups_offset.len() - 1
    }
}

#[cfg(test)]
impl Index<usize> for GroupInfo {
    type Output = [(usize, usize)];

    fn index(&self, index: usize) -> &Self::Output {
        let start = self.groups_offset[index];
        let end = self.groups_offset[index + 1];
        &self.groups_flat[start..end]
    }
}

// Connectivity information of a puzzle board.
#[cfg(test)]
struct BoardInfo {
    units: GroupInfo,
    potential_units: GroupInfo,
}

struct BoardManager {
    height: usize,
    width: usize,
    decision_stack: Vec<usize>,

    // borders between horizontally adjacent cells
    horizontal_borders: Grid<Border>,

    // borders between vertically adjacent cells
    vertical_borders: Grid<Border>,
}

impl BoardManager {
    pub fn new(height: usize, width: usize) -> BoardManager {
        BoardManager {
            height,
            width,
            decision_stack: vec![],
            horizontal_borders: Grid::new(height, width - 1, Border::Undecided),
            vertical_borders: Grid::new(height - 1, width, Border::Undecided),
        }
    }

    fn horizontal_idx(&self, y: usize, x: usize) -> usize {
        y * (self.width - 1) + x
    }

    fn vertical_idx(&self, y: usize, x: usize) -> usize {
        self.height * (self.width - 1) + y * self.width + x
    }

    fn idx_to_border(&self, idx: usize) -> (bool, usize, usize) {
        if idx >= self.height * (self.width - 1) {
            let idx = idx - self.height * (self.width - 1);
            let y = idx / self.width;
            let x = idx % self.width;
            (true, y, x)
        } else {
            let y = idx / (self.width - 1);
            let x = idx % (self.width - 1);
            (false, y, x)
        }
    }

    pub fn decide(&mut self, idx: usize, value: bool) {
        let (is_vertical, y, x) = self.idx_to_border(idx);

        if is_vertical {
            assert_eq!(self.vertical_borders[(y, x)], Border::Undecided);
            self.vertical_borders[(y, x)] = if value {
                Border::Wall
            } else {
                Border::Connected
            };
        } else {
            assert_eq!(self.horizontal_borders[(y, x)], Border::Undecided);
            self.horizontal_borders[(y, x)] = if value {
                Border::Wall
            } else {
                Border::Connected
            };
        }

        self.decision_stack.push(idx);
    }

    pub fn undo(&mut self) {
        assert!(!self.decision_stack.is_empty());
        let top = self.decision_stack.pop().unwrap();
        let (is_vertical, y, x) = self.idx_to_border(top);

        if is_vertical {
            assert_ne!(self.vertical_borders[(y, x)], Border::Undecided);
            self.vertical_borders[(y, x)] = Border::Undecided;
        } else {
            assert_ne!(self.horizontal_borders[(y, x)], Border::Undecided);
            self.horizontal_borders[(y, x)] = Border::Undecided;
        }
    }

    #[cfg(test)]
    pub fn reason_for_unit_and_its_boundary(
        &self,
        info: &BoardInfo,
        unit_id: usize,
    ) -> Vec<(usize, bool)> {
        let mut ret = vec![];

        for &(y, x) in &info.units[unit_id] {
            if y < self.height - 1
                && info.units.group_id[(y + 1, x)] == unit_id
                && self.vertical_borders[(y, x)] == Border::Connected
            {
                ret.push((self.vertical_idx(y, x), false));
            }
            if x < self.width - 1
                && info.units.group_id[(y, x + 1)] == unit_id
                && self.horizontal_borders[(y, x)] == Border::Connected
            {
                ret.push((self.horizontal_idx(y, x), false));
            }
            if y > 0 && self.vertical_borders[(y - 1, x)] == Border::Wall {
                ret.push((self.vertical_idx(y - 1, x), true));
            }
            if x > 0 && self.horizontal_borders[(y, x - 1)] == Border::Wall {
                ret.push((self.horizontal_idx(y, x - 1), true));
            }
            if y < self.height - 1 && self.vertical_borders[(y, x)] == Border::Wall {
                ret.push((self.vertical_idx(y, x), true));
            }
            if x < self.width - 1 && self.horizontal_borders[(y, x)] == Border::Wall {
                ret.push((self.horizontal_idx(y, x), true));
            }
        }

        ret
    }

    #[cfg(test)]
    pub fn reason_for_potential_unit_boundary(
        &self,
        info: &BoardInfo,
        unit_id: usize,
    ) -> Vec<(usize, bool)> {
        let mut ret = vec![];

        for &(y, x) in &info.potential_units[unit_id] {
            if y > 0
                && info.potential_units.group_id[(y - 1, x)] != unit_id
                && self.vertical_borders[(y - 1, x)] == Border::Wall
            {
                ret.push((self.vertical_idx(y - 1, x), true));
            }
            if y < self.height - 1
                && info.potential_units.group_id[(y + 1, x)] != unit_id
                && self.vertical_borders[(y, x)] == Border::Wall
            {
                ret.push((self.vertical_idx(y, x), true));
            }
            if x > 0
                && info.potential_units.group_id[(y, x - 1)] != unit_id
                && self.horizontal_borders[(y, x - 1)] == Border::Wall
            {
                ret.push((self.horizontal_idx(y, x - 1), true));
            }
            if x < self.width - 1
                && info.potential_units.group_id[(y, x + 1)] != unit_id
                && self.horizontal_borders[(y, x)] == Border::Wall
            {
                ret.push((self.horizontal_idx(y, x), true));
            }
        }

        ret
    }

    pub fn reason_for_path(
        &self,
        y1: usize,
        x1: usize,
        y2: usize,
        x2: usize,
    ) -> Vec<(usize, bool)> {
        let mut bfs: Grid<Option<(usize, usize)>> = Grid::new(self.height, self.width, None);
        bfs[(y1, x1)] = Some((y1, x1));

        let mut qu = std::collections::VecDeque::<(usize, usize)>::new();
        qu.push_back((y1, x1));
        while let Some((y, x)) = qu.pop_front() {
            if y == y2 && x == x2 {
                break;
            }

            if y > 0
                && self.vertical_borders[(y - 1, x)] == Border::Connected
                && bfs[(y - 1, x)].is_none()
            {
                bfs[(y - 1, x)] = Some((y, x));
                qu.push_back((y - 1, x));
            }
            if y < self.height - 1
                && self.vertical_borders[(y, x)] == Border::Connected
                && bfs[(y + 1, x)].is_none()
            {
                bfs[(y + 1, x)] = Some((y, x));
                qu.push_back((y + 1, x));
            }
            if x > 0
                && self.horizontal_borders[(y, x - 1)] == Border::Connected
                && bfs[(y, x - 1)].is_none()
            {
                bfs[(y, x - 1)] = Some((y, x));
                qu.push_back((y, x - 1));
            }
            if x < self.width - 1
                && self.horizontal_borders[(y, x)] == Border::Connected
                && bfs[(y, x + 1)].is_none()
            {
                bfs[(y, x + 1)] = Some((y, x));
                qu.push_back((y, x + 1));
            }
        }

        assert!(bfs[(y2, x2)].is_some());

        let mut ret = vec![];
        let mut y = y2;
        let mut x = x2;

        while !(y == y1 && x == x1) {
            let (yf, xf) = bfs[(y, x)].unwrap();

            if y == yf {
                ret.push((self.horizontal_idx(y, x.min(xf)), false));
            } else {
                ret.push((self.vertical_idx(y.min(yf), x), false));
            }

            y = yf;
            x = xf;
        }

        ret
    }

    #[cfg(test)]
    pub fn compute_board_info(&self) -> BoardInfo {
        BoardInfo {
            units: self.compute_connected_components(false),
            potential_units: self.compute_connected_components(true),
        }
    }

    #[cfg(test)]
    pub fn compute_connected_components(&self, is_potential: bool) -> GroupInfo {
        let mut group_id = Grid::new(self.height, self.width, NO_GROUP);
        let mut stack = vec![];
        let mut last_id = 0;

        for y in 0..self.height {
            for x in 0..self.width {
                if group_id[(y, x)] != NO_GROUP {
                    continue;
                }

                assert!(stack.is_empty());

                group_id[(y, x)] = last_id;
                stack.push((y, x));

                while let Some((y, x)) = stack.pop() {
                    let mut traverse = |y2: usize, x2: usize, border: Border| {
                        if border == Border::Connected
                            || (is_potential && border == Border::Undecided)
                        {
                            if group_id[(y2, x2)] == NO_GROUP {
                                group_id[(y2, x2)] = last_id;
                                stack.push((y2, x2));
                            }
                        }
                    };

                    if y > 0 {
                        traverse(y - 1, x, self.vertical_borders[(y - 1, x)]);
                    }
                    if y < self.height - 1 {
                        traverse(y + 1, x, self.vertical_borders[(y, x)]);
                    }
                    if x > 0 {
                        traverse(y, x - 1, self.horizontal_borders[(y, x - 1)]);
                    }
                    if x < self.width - 1 {
                        traverse(y, x + 1, self.horizontal_borders[(y, x)]);
                    }
                }

                last_id += 1;
            }
        }

        GroupInfo::new(group_id)
    }
}

struct SendaiShapeConstraint {
    board: BoardManager,
    // Cached position of the first cell of a possible translated twin.
    witness: Vec<(i32, i32)>,
    // cells whose unit has to be examined again
    dirty: Vec<u32>,
    is_dirty: Vec<bool>,
    // claims[c]: first cells of the closed units whose accepted twin covers the cell c
    claims: Vec<Vec<u32>>,
    mark: Vec<u32>,
    unit_of: Vec<u32>,
    stamp: u32,
}

impl SendaiShapeConstraint {
    fn new(h: usize, w: usize) -> SendaiShapeConstraint {
        SendaiShapeConstraint {
            board: BoardManager::new(h, w),
            witness: vec![(-1, -1); h * w],
            dirty: (0..(h * w) as u32).collect(),
            is_dirty: vec![true; h * w],
            claims: vec![vec![]; h * w],
            mark: vec![0; h * w],
            unit_of: vec![0; h * w],
            stamp: 0,
        }
    }

    fn touch(&mut self, cell: usize) {
        if !self.is_dirty[cell] {
            self.is_dirty[cell] = true;
            self.dirty.push(cell as u32);
        }
    }

    // the two cells of a border
    fn border_cells(&self, index: usize) -> (usize, usize) {
        let (is_vertical, y, x) = self.board.idx_to_border(index);
        let w = self.board.width;
        if is_vertical {
            (y * w + x, (y + 1) * w + x)
        } else {
            (y * w + x, y * w + x + 1)
        }
    }
}

impl SimpleCustomConstraint for SendaiShapeConstraint {
    fn lazy_propagation(&self) -> bool {
        true
    }

    fn initialize_sat(&mut self, num_inputs: usize) {
        assert_eq!(
            num_inputs,
            self.board.height * (self.board.width - 1) + (self.board.height - 1) * self.board.width
        );
    }

    fn notify(&mut self, index: usize, value: bool) {
        self.board.decide(index, value);
        let (p, q) = self.border_cells(index);
        for c in [p, q] {
            self.touch(c);
            // a twin that covers the cell may not fit any more
            let keys = std::mem::take(&mut self.claims[c]);
            for key in keys {
                self.touch(key as usize);
            }
        }
    }

    fn undo(&mut self) {
        let index = *self.board.decision_stack.last().unwrap();
        let (p, q) = self.border_cells(index);
        self.touch(p);
        self.touch(q);
        self.board.undo();
    }

    fn find_inconsistency(&mut self) -> Option<Vec<(usize, bool)>> {
        self.find_inconsistency_incr()
    }
}

impl SendaiShapeConstraint {
    /// Check completed cities whose borders or possible twin may have changed since the last
    /// successful check. Unfinished cities can be deferred until their boundaries are complete.
    /// Check contradictions in row-major order to make the learned reasons deterministic.
    fn find_inconsistency_incr(&mut self) -> Option<Vec<(usize, bool)>> {
        if self.dirty.is_empty() {
            return None;
        }
        let height = self.board.height;
        let width = self.board.width;
        let hi = height as i32;
        let wi = width as i32;
        // Reuse the component labels without clearing the entire grid on every check.
        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            self.mark.fill(0);
            self.stamp = 1;
        }
        let stamp = self.stamp;

        // the units of the dirty cells
        let mut units: Vec<Vec<(usize, usize)>> = vec![];
        let mut stack = vec![];
        for di in 0..self.dirty.len() {
            let c = self.dirty[di] as usize;
            if self.mark[c] == stamp {
                continue;
            }
            let id = units.len() as u32;
            let mut cells = vec![];
            self.mark[c] = stamp;
            self.unit_of[c] = id;
            stack.push((c / width, c % width));
            while let Some((y, x)) = stack.pop() {
                cells.push((y, x));
                let mut go = |y2: usize, x2: usize, border: Border| {
                    let c2 = y2 * width + x2;
                    if border == Border::Connected && self.mark[c2] != stamp {
                        self.mark[c2] = stamp;
                        self.unit_of[c2] = id;
                        stack.push((y2, x2));
                    }
                };
                if y > 0 {
                    go(y - 1, x, self.board.vertical_borders[(y - 1, x)]);
                }
                if y < height - 1 {
                    go(y + 1, x, self.board.vertical_borders[(y, x)]);
                }
                if x > 0 {
                    go(y, x - 1, self.board.horizontal_borders[(y, x - 1)]);
                }
                if x < width - 1 {
                    go(y, x + 1, self.board.horizontal_borders[(y, x)]);
                }
            }
            cells.sort();
            units.push(cells);
        }
        let unit_at = |s: &Self, y: usize, x: usize| -> u32 {
            let c = y * width + x;
            if s.mark[c] == stamp {
                s.unit_of[c]
            } else {
                !0
            }
        };

        // no extra wall (the first one in the order of the full check)
        let mut extra: Option<(usize, usize, bool)> = None;
        for (i, cells) in units.iter().enumerate() {
            for &(y, x) in cells {
                if y < height - 1
                    && self.board.vertical_borders[(y, x)] == Border::Wall
                    && unit_at(self, y + 1, x) == i as u32
                {
                    let cand = (y, x, false);
                    if extra.map_or(true, |e| cand < e) {
                        extra = Some(cand);
                    }
                }
                if x < width - 1
                    && self.board.horizontal_borders[(y, x)] == Border::Wall
                    && unit_at(self, y, x + 1) == i as u32
                {
                    let cand = (y, x, true);
                    if extra.map_or(true, |e| cand < e) {
                        extra = Some(cand);
                    }
                }
            }
        }
        if let Some((y, x, horizontal)) = extra {
            if horizontal {
                let mut ret = self.board.reason_for_path(y, x, y, x + 1);
                ret.push((self.board.horizontal_idx(y, x), true));
                return Some(ret);
            } else {
                let mut ret = self.board.reason_for_path(y, x, y + 1, x);
                ret.push((self.board.vertical_idx(y, x), true));
                return Some(ret);
            }
        }

        let mut order: Vec<usize> = (0..units.len()).collect();
        order.sort_by_key(|&i| units[i][0]);
        for &i in &order {
            let unit = &units[i];
            let iu = i as u32;
            let mut cells = vec![];
            let mut connections = vec![];
            let mut disconnections = vec![];
            let mut open = false;
            for &(y, x) in unit {
                cells.push((y as i32, x as i32));
                if y < height - 1 && unit_at(self, y + 1, x) == iu {
                    connections.push((y as i32 * 2 + 1, x as i32 * 2));
                }
                if x < width - 1 && unit_at(self, y, x + 1) == iu {
                    connections.push((y as i32 * 2, x as i32 * 2 + 1));
                }
                if y == 0 || self.board.vertical_borders[(y - 1, x)] == Border::Wall {
                    disconnections.push((y as i32 * 2 - 1, x as i32 * 2));
                } else if unit_at(self, y - 1, x) != iu {
                    open = true;
                }
                if y == height - 1 || self.board.vertical_borders[(y, x)] == Border::Wall {
                    disconnections.push((y as i32 * 2 + 1, x as i32 * 2));
                } else if unit_at(self, y + 1, x) != iu {
                    open = true;
                }
                if x == 0 || self.board.horizontal_borders[(y, x - 1)] == Border::Wall {
                    disconnections.push((y as i32 * 2, x as i32 * 2 - 1));
                } else if unit_at(self, y, x - 1) != iu {
                    open = true;
                }
                if x == width - 1 || self.board.horizontal_borders[(y, x)] == Border::Wall {
                    disconnections.push((y as i32 * 2, x as i32 * 2 + 1));
                } else if unit_at(self, y, x + 1) != iu {
                    open = true;
                }
                if open {
                    break;
                }
            }
            if open {
                continue;
            }
            let in_unit = |s: &Self, y: i32, x: i32| {
                0 <= y && y < hi && 0 <= x && x < wi && unit_at(s, y as usize, x as usize) == iu
            };
            let mut outer = vec![];
            for &(y, x) in &cells {
                for (dy, dx) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    if !in_unit(self, y + dy, x + dx)
                        && 0 <= y + dy
                        && y + dy < hi
                        && 0 <= x + dx
                        && x + dx < wi
                    {
                        outer.push((y + dy, x + dx));
                    }
                }
            }
            let test = |s: &Self, ty: i32, tx: i32| -> Option<Option<(usize, bool)>> {
                for &(cy, cx) in &cells {
                    let (y2, x2) = (cy + ty, cx + tx);
                    if y2 < 0 || y2 >= hi || x2 < 0 || x2 >= wi || in_unit(s, y2, x2) {
                        return Some(None);
                    }
                }
                for (list, bad) in [
                    (&connections, Border::Wall),
                    (&disconnections, Border::Connected),
                ] {
                    for &(dy, dx) in list.iter() {
                        let (y2, x2) = (dy + ty * 2, dx + tx * 2);
                        if y2 < 0 || y2 >= hi * 2 - 1 || x2 < 0 || x2 >= wi * 2 - 1 {
                            continue;
                        }
                        let (yy, xx) = ((y2 / 2) as usize, (x2 / 2) as usize);
                        if y2 % 2 == 1 {
                            if s.board.vertical_borders[(yy, xx)] == bad {
                                return Some(Some((
                                    s.board.vertical_idx(yy, xx),
                                    bad == Border::Wall,
                                )));
                            }
                        } else if s.board.horizontal_borders[(yy, xx)] == bad {
                            return Some(Some((
                                s.board.horizontal_idx(yy, xx),
                                bad == Border::Wall,
                            )));
                        }
                    }
                }
                None
            };
            let key = cells[0].0 as usize * width + cells[0].1 as usize;
            let mut found = None;
            if self.witness[key] != (-1, -1) {
                let (ty, tx) = (
                    self.witness[key].0 - cells[0].0,
                    self.witness[key].1 - cells[0].1,
                );
                let touches = outer
                    .iter()
                    .any(|&(oy, ox)| in_unit(self, oy - ty, ox - tx));
                if touches && test(self, ty, tx).is_none() {
                    found = Some((ty, tx));
                }
            }
            let mut reason = vec![];
            if found.is_none() {
                let mut ts = std::collections::BTreeSet::new();
                for &(oy, ox) in &outer {
                    for &(cy, cx) in &cells {
                        ts.insert((oy - cy, ox - cx));
                    }
                }
                for &(ty, tx) in &ts {
                    match test(self, ty, tx) {
                        None => {
                            found = Some((ty, tx));
                            break;
                        }
                        Some(Some(lit)) => reason.push(lit),
                        Some(None) => (),
                    }
                }
            }
            match found {
                Some((ty, tx)) => {
                    self.witness[key] = (cells[0].0 + ty, cells[0].1 + tx);
                    for &(cy, cx) in &cells {
                        let c2 = (cy + ty) as usize * width + (cx + tx) as usize;
                        if !self.claims[c2].contains(&(key as u32)) {
                            self.claims[c2].push(key as u32);
                        }
                    }
                }
                None => {
                    for &(y, x) in unit {
                        if y < height - 1
                            && self.board.vertical_borders[(y, x)] == Border::Connected
                        {
                            reason.push((self.board.vertical_idx(y, x), false));
                        }
                        if x < width - 1
                            && self.board.horizontal_borders[(y, x)] == Border::Connected
                        {
                            reason.push((self.board.horizontal_idx(y, x), false));
                        }
                        if y > 0 && self.board.vertical_borders[(y - 1, x)] == Border::Wall {
                            reason.push((self.board.vertical_idx(y - 1, x), true));
                        }
                        if x > 0 && self.board.horizontal_borders[(y, x - 1)] == Border::Wall {
                            reason.push((self.board.horizontal_idx(y, x - 1), true));
                        }
                        if y < height - 1 && self.board.vertical_borders[(y, x)] == Border::Wall {
                            reason.push((self.board.vertical_idx(y, x), true));
                        }
                        if x < width - 1 && self.board.horizontal_borders[(y, x)] == Border::Wall {
                            reason.push((self.board.horizontal_idx(y, x), true));
                        }
                    }
                    reason.sort();
                    reason.dedup();
                    return Some(reason);
                }
            }
        }

        for &c in &self.dirty {
            self.is_dirty[c as usize] = false;
        }
        self.dirty.clear();
        None
    }
}

struct CityCountConstraint {
    num_vertices: usize,
    edges: Vec<(usize, usize)>,
    city_count: usize,
    decision_stack: Vec<usize>,
    adj: Vec<Vec<(usize, usize)>>, // adjacency list: (neighbor_vertex, edge_index)
    borders: Vec<Border>,
}

impl CityCountConstraint {
    pub fn new(
        num_vertices: usize,
        edges: Vec<(usize, usize)>,
        city_count: usize,
    ) -> CityCountConstraint {
        let mut adj = vec![vec![]; num_vertices];
        for (i, &(u, v)) in edges.iter().enumerate() {
            adj[u].push((v, i));
            adj[v].push((u, i));
        }
        let num_edges = edges.len();

        CityCountConstraint {
            num_vertices,
            edges,
            city_count,
            decision_stack: vec![],
            adj,
            borders: vec![Border::Undecided; num_edges],
        }
    }
}

struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> UnionFind {
        UnionFind {
            parent: (0..n).collect(),
        }
    }

    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    pub fn unite(&mut self, x: usize, y: usize) -> bool {
        let x = self.find(x);
        let y = self.find(y);
        if x != y {
            self.parent[x] = y;
            true
        } else {
            false
        }
    }
}

impl SimpleCustomConstraint for CityCountConstraint {
    fn lazy_propagation(&self) -> bool {
        true
    }

    fn initialize_sat(&mut self, num_inputs: usize) {
        assert_eq!(num_inputs, self.edges.len());
    }

    fn notify(&mut self, index: usize, value: bool) {
        assert_eq!(self.borders[index], Border::Undecided);
        self.borders[index] = if value {
            Border::Wall
        } else {
            Border::Connected
        };
        self.decision_stack.push(index);
    }

    fn undo(&mut self) {
        assert!(!self.decision_stack.is_empty());
        let top = self.decision_stack.pop().unwrap();
        self.borders[top] = Border::Undecided;
    }

    fn find_inconsistency(&mut self) -> Option<Vec<(usize, bool)>> {
        self.find_inconsistency_impl()
    }
}

impl CityCountConstraint {
    fn find_inconsistency_impl(&mut self) -> Option<Vec<(usize, bool)>> {
        let mut union_find = UnionFind::new(self.num_vertices);

        let mut num_max_components = self.num_vertices;
        // A spanning forest alone proves that too many cities have been joined.
        let mut forest = vec![];
        for (i, &(u, v)) in self.edges.iter().enumerate() {
            if self.borders[i] == Border::Connected {
                if union_find.unite(u, v) {
                    forest.push((i, false));
                    num_max_components -= 1;
                    if num_max_components < self.city_count {
                        return Some(forest);
                    }
                }
            }
        }

        let mut num_min_components = 0;
        let mut comp = vec![!0usize; self.num_vertices];

        for i in 0..self.num_vertices {
            if comp[i] != !0 {
                continue;
            }
            let mut stack = vec![i];
            comp[i] = num_min_components;
            while let Some(u) = stack.pop() {
                for &(v, edge_idx) in &self.adj[u] {
                    if self.borders[edge_idx] != Border::Wall && comp[v] == !0 {
                        comp[v] = num_min_components;
                        stack.push(v);
                    }
                }
            }
            num_min_components += 1;
        }

        if num_min_components > self.city_count {
            // Only walls separating potential components are needed to prove the lower bound.
            let mut reason = vec![];
            for (i, &(u, v)) in self.edges.iter().enumerate() {
                if self.borders[i] == Border::Wall && comp[u] != comp[v] {
                    reason.push((i, true));
                }
            }
            Some(reason)
        } else {
            None
        }
    }
}

#[cfg(test)]
struct OriginalShapeConstraint {
    board: BoardManager,
}

#[cfg(test)]
impl SimpleCustomConstraint for OriginalShapeConstraint {
    fn lazy_propagation(&self) -> bool {
        true
    }

    fn initialize_sat(&mut self, num_inputs: usize) {
        assert_eq!(
            num_inputs,
            self.board.height * (self.board.width - 1) + (self.board.height - 1) * self.board.width
        );
    }

    fn notify(&mut self, index: usize, value: bool) {
        self.board.decide(index, value);
    }

    fn undo(&mut self) {
        self.board.undo();
    }

    fn find_inconsistency(&mut self) -> Option<Vec<(usize, bool)>> {
        let height = self.board.height;
        let width = self.board.width;
        let info = self.board.compute_board_info();

        // no extra wall
        for y in 0..height {
            for x in 0..width {
                if y < height - 1
                    && self.board.vertical_borders[(y, x)] == Border::Wall
                    && info.units.group_id[(y, x)] == info.units.group_id[(y + 1, x)]
                {
                    let mut ret = self.board.reason_for_path(y, x, y + 1, x);
                    ret.push((self.board.vertical_idx(y, x), true));
                    return Some(ret);
                }
                if x < width - 1
                    && self.board.horizontal_borders[(y, x)] == Border::Wall
                    && info.units.group_id[(y, x)] == info.units.group_id[(y, x + 1)]
                {
                    let mut ret = self.board.reason_for_path(y, x, y, x + 1);
                    ret.push((self.board.horizontal_idx(y, x), true));
                    return Some(ret);
                }
            }
        }

        // For each unit, we must find the same shape in adjacent potential units (or the same potential unit)
        let mut adjacent_potential_units_flat = vec![];
        for y in 0..height {
            for x in 0..width {
                if y < height - 1 && self.board.vertical_borders[(y, x)] == Border::Wall {
                    let i = info.potential_units.group_id[(y, x)];
                    let j = info.potential_units.group_id[(y + 1, x)];
                    adjacent_potential_units_flat.push((i, j));
                    adjacent_potential_units_flat.push((j, i));
                }
                if x < width - 1 && self.board.horizontal_borders[(y, x)] == Border::Wall {
                    let i = info.potential_units.group_id[(y, x)];
                    let j = info.potential_units.group_id[(y, x + 1)];
                    adjacent_potential_units_flat.push((i, j));
                    adjacent_potential_units_flat.push((j, i));
                }
            }
        }
        for i in 0..info.potential_units.num_groups() {
            adjacent_potential_units_flat.push((i, i));
        }

        adjacent_potential_units_flat.sort();
        adjacent_potential_units_flat.dedup();

        for i in 0..info.units.num_groups() {
            let mut cells = vec![];
            let mut connections = vec![];
            let mut disconnections = vec![];

            for &(y, x) in &info.units[i] {
                cells.push((y as i32, x as i32));

                if y < height - 1 && info.units.group_id[(y + 1, x)] == i {
                    connections.push((y as i32 * 2 + 1, x as i32 * 2));
                }
                if x < width - 1 && info.units.group_id[(y, x + 1)] == i {
                    connections.push((y as i32 * 2, x as i32 * 2 + 1));
                }

                if y == 0 || self.board.vertical_borders[(y - 1, x)] == Border::Wall {
                    disconnections.push((y as i32 * 2 - 1, x as i32 * 2));
                }
                if y == height - 1 || self.board.vertical_borders[(y, x)] == Border::Wall {
                    disconnections.push((y as i32 * 2 + 1, x as i32 * 2));
                }
                if x == 0 || self.board.horizontal_borders[(y, x - 1)] == Border::Wall {
                    disconnections.push((y as i32 * 2, x as i32 * 2 - 1));
                }
                if x == width - 1 || self.board.horizontal_borders[(y, x)] == Border::Wall {
                    disconnections.push((y as i32 * 2, x as i32 * 2 + 1));
                }
            }

            let mut reason = vec![];
            let mut isok = false;

            'outer: for y in 0..(height as i32) {
                'inner: for x in 0..(width as i32) {
                    let mut has_adj_potential_unit = false;
                    for &(dy, dx) in &cells {
                        let y2 = y - cells[0].0 + dy;
                        let x2 = x - cells[0].1 + dx;
                        if y2 < 0 || y2 >= height as i32 || x2 < 0 || x2 >= width as i32 {
                            continue 'inner;
                        }
                        if info.units.group_id[(y2 as usize, x2 as usize)] == i {
                            continue 'inner;
                        }

                        if adjacent_potential_units_flat
                            .binary_search(&(
                                info.potential_units.group_id
                                    [(cells[0].0 as usize, cells[0].1 as usize)],
                                info.potential_units.group_id[(y2 as usize, x2 as usize)],
                            ))
                            .is_ok()
                        {
                            has_adj_potential_unit = true;
                        }
                    }
                    if !has_adj_potential_unit {
                        continue;
                    }

                    for &(dy, dx) in &connections {
                        let y2 = y * 2 - cells[0].0 * 2 + dy;
                        let x2 = x * 2 - cells[0].1 * 2 + dx;

                        if y2 < 0
                            || y2 >= (height as i32) * 2 - 1
                            || x2 < 0
                            || x2 >= (width as i32) * 2 - 1
                        {
                            continue 'inner;
                        }

                        if y2 % 2 == 1 {
                            if self.board.vertical_borders[((y2 / 2) as usize, (x2 / 2) as usize)]
                                == Border::Wall
                            {
                                reason.push((
                                    self.board
                                        .vertical_idx((y2 / 2) as usize, (x2 / 2) as usize),
                                    true,
                                ));
                                continue 'inner;
                            }
                        } else {
                            if self.board.horizontal_borders[((y2 / 2) as usize, (x2 / 2) as usize)]
                                == Border::Wall
                            {
                                reason.push((
                                    self.board
                                        .horizontal_idx((y2 / 2) as usize, (x2 / 2) as usize),
                                    true,
                                ));
                                continue 'inner;
                            }
                        }
                    }
                    for &(dy, dx) in &disconnections {
                        let y2 = y * 2 - cells[0].0 * 2 + dy;
                        let x2 = x * 2 - cells[0].1 * 2 + dx;

                        if y2 < 0
                            || y2 >= (height as i32) * 2 - 1
                            || x2 < 0
                            || x2 >= (width as i32) * 2 - 1
                        {
                            continue;
                        }

                        if y2 % 2 == 1 {
                            if self.board.vertical_borders[((y2 / 2) as usize, (x2 / 2) as usize)]
                                == Border::Connected
                            {
                                reason.push((
                                    self.board
                                        .vertical_idx((y2 / 2) as usize, (x2 / 2) as usize),
                                    false,
                                ));
                                continue 'inner;
                            }
                        } else {
                            if self.board.horizontal_borders[((y2 / 2) as usize, (x2 / 2) as usize)]
                                == Border::Connected
                            {
                                reason.push((
                                    self.board
                                        .horizontal_idx((y2 / 2) as usize, (x2 / 2) as usize),
                                    false,
                                ));
                                continue 'inner;
                            }
                        }
                    }

                    isok = true;
                    break 'outer;
                }
            }

            if !isok {
                reason.extend(self.board.reason_for_unit_and_its_boundary(&info, i));

                let p_unit =
                    info.potential_units.group_id[(cells[0].0 as usize, cells[0].1 as usize)];
                for &(i2, j2) in &adjacent_potential_units_flat {
                    if i2 == p_unit {
                        reason.extend(self.board.reason_for_potential_unit_boundary(&info, j2));
                    }
                }

                // visualize reason
                let mut vis = vec![vec![' '; width * 2 - 1]; height * 2 - 1];
                for &(idx, val) in &reason {
                    let (is_vertical, y, x) = self.board.idx_to_border(idx);
                    if is_vertical {
                        vis[y * 2 + 1][x * 2] = if val { '-' } else { 'x' };
                    } else {
                        vis[y * 2][x * 2 + 1] = if val { '|' } else { 'x' };
                    }
                }
                for y in 0..(height - 1) {
                    for x in 0..(width - 1) {
                        vis[y * 2 + 1][x * 2 + 1] = '+';
                    }
                }

                return Some(reason);
            }
        }

        None
    }
}

type Problem = (graph::InnerGridEdges<Vec<Vec<bool>>>, Vec<Option<i32>>);

fn combinator() -> impl Combinator<Problem> {
    Size::new(RoomsWithValues::new(Choice::new(vec![
        Box::new(Optionalize::new(HexInt)),
        Box::new(Spaces::new(None, 'g')),
        Box::new(Dict::new(Some(-1), ".")),
    ])))
}

pub fn serialize_problem(problem: &Problem) -> Option<String> {
    let height = problem.0.vertical.len();
    let width = problem.0.vertical[0].len() + 1;
    problem_to_url_with_context_pzprxs(
        combinator(),
        "sendai",
        problem.clone(),
        &Context::sized(height, width),
    )
}

pub fn deserialize_problem(url: &str) -> Option<Problem> {
    url_to_problem(combinator(), &["sendai"], url)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A random board: the rooms grow by merging adjacent cells, and most rooms get a clue.
    fn random_problem(rng: &mut impl rand::Rng, max_h: usize, max_w: usize) -> Problem {
        use rand::seq::SliceRandom;

        let h = rng.gen_range(2..=max_h);
        let w = rng.gen_range(2..=max_w);
        let mut pairs = vec![];
        for y in 0..h {
            for x in 0..w {
                if y + 1 < h {
                    pairs.push((y * w + x, (y + 1) * w + x));
                }
                if x + 1 < w {
                    pairs.push((y * w + x, y * w + x + 1));
                }
            }
        }
        pairs.shuffle(rng);
        let num_rooms = if rng.gen_bool(0.25) {
            1
        } else {
            rng.gen_range(1..=(h * w).min(6))
        };
        let mut union_find = UnionFind::new(h * w);
        let mut remaining = h * w;
        for &(a, b) in &pairs {
            if remaining == num_rooms {
                break;
            }
            if union_find.unite(a, b) {
                remaining -= 1;
            }
        }
        let mut borders = graph::InnerGridEdges {
            horizontal: vec![vec![false; w]; h - 1],
            vertical: vec![vec![false; w - 1]; h],
        };
        for &(a, b) in &pairs {
            if union_find.find(a) != union_find.find(b) {
                if b == a + 1 {
                    borders.vertical[a / w][a % w] = true;
                } else {
                    borders.horizontal[a / w][a % w] = true;
                }
            }
        }
        let clues = graph::borders_to_room_partition(&borders)
            .rooms
            .iter()
            .map(|room| {
                let size = room.len() as i32;
                match rng.gen_range(0..20) {
                    0 => Some(-1),
                    1 => Some(if rng.gen_bool(0.5) { 0 } else { size + 1 }),
                    2..=4 if size <= 5 => None,
                    _ => Some(rng.gen_range(1..=size.min(8))),
                }
            })
            .collect();
        (borders, clues)
    }

    type AnswerSet = std::collections::BTreeSet<(Vec<Vec<bool>>, Vec<Vec<bool>>)>;

    // All the answers of a board, or None if there are more than `limit`.
    fn answer_set(problem: &Problem, redundant: bool, limit: usize) -> Option<AnswerSet> {
        let mut answers = AnswerSet::new();
        if let Some((solver, edges)) = build_solver(&problem.0, &problem.1, redundant) {
            for model in solver.answer_iter() {
                if answers.len() == limit {
                    return None;
                }
                let answer = model.get(&edges);
                let decided = |rows: Vec<Vec<Option<bool>>>| -> Vec<Vec<bool>> {
                    rows.into_iter()
                        .map(|row| row.into_iter().map(|v| v.unwrap()).collect())
                        .collect()
                };
                answers.insert((decided(answer.horizontal), decided(answer.vertical)));
            }
        }
        Some(answers)
    }

    // The redundant constraints must not change the set of answers.
    // Returns the number of boards with no answer, one answer and several answers.
    fn compare_answer_sets(problems: impl Iterator<Item = Problem>, limit: usize) -> [usize; 3] {
        let mut categories = [0; 3];
        for problem in problems {
            // The original model enumerates first: it is the one that can be too slow.
            let Some(expected) = answer_set(&problem, false, limit) else {
                continue;
            };
            let actual = answer_set(&problem, true, limit);
            assert_eq!(actual.as_ref(), Some(&expected), "{problem:?}");
            categories[expected.len().min(2)] += 1;
        }
        categories
    }

    // A board that is a single room, for the bounds that only apply there.
    fn single_room_problem(h: usize, w: usize, clue: i32) -> Problem {
        let borders = graph::InnerGridEdges {
            horizontal: vec![vec![false; w]; h - 1],
            vertical: vec![vec![false; w - 1]; h],
        };
        (borders, vec![Some(clue)])
    }

    #[test]
    fn test_sendai_answer_sets() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::StdRng::seed_from_u64(42);
        let random = (0..150).map(|_| random_problem(&mut rng, 3, 4));
        let categories = compare_answer_sets(random, 500);
        assert!(categories.iter().all(|&n| n > 0), "{categories:?}");

        let single = (1..=9).map(|clue| single_room_problem(3, 3, clue));
        let categories = compare_answer_sets(single, 500);
        assert_eq!(categories.iter().sum::<usize>(), 9);
    }

    // More boards (about a minute in release mode):
    // `cargo test --release -p cspuz_rs_puzzles -- --ignored test_sendai_answer_sets_long`.
    #[test]
    #[ignore]
    fn test_sendai_answer_sets_long() {
        use rand::SeedableRng;
        let mut rng = rand::rngs::StdRng::seed_from_u64(20270102);
        let random = (0..10000).map(|_| random_problem(&mut rng, 4, 4));
        let categories = compare_answer_sets(random, 2000);
        println!("random boards: {categories:?}");

        let mut single = vec![];
        for (h, w) in [(2, 2), (2, 3), (3, 3), (2, 5), (3, 4), (4, 4)] {
            for clue in 1..=(h * w) as i32 {
                single.push(single_room_problem(h, w, clue));
            }
        }
        let categories = compare_answer_sets(single.into_iter(), 100000);
        println!("single-room boards: {categories:?}");
    }

    fn problem_for_tests() -> Problem {
        let borders = graph::InnerGridEdges {
            horizontal: crate::util::tests::to_bool_2d([
                [1, 0, 0, 1, 1],
                [0, 1, 0, 0, 0],
                [0, 0, 0, 1, 1],
                [1, 0, 0, 0, 0],
            ]),
            vertical: crate::util::tests::to_bool_2d([
                [0, 1, 1, 0],
                [1, 1, 0, 0],
                [1, 1, 0, 0],
                [1, 1, 1, 0],
                [1, 1, 1, 0],
            ]),
        };
        let clues = vec![Some(1), Some(4), None, None, None, Some(2), None];
        (borders, clues)
    }

    #[test]
    fn test_sendai_problem() {
        let (borders, clues) = problem_for_tests();
        let ans = solve_sendai(&borders, &clues);
        assert!(ans.is_some());
        let ans = ans.unwrap();

        let expected = graph::BoolInnerGridEdgesIrrefutableFacts {
            horizontal: crate::util::tests::to_option_bool_2d([
                [1, 0, 1, 1, 1],
                [1, 1, 1, 0, 0],
                [1, 0, 0, 1, 1],
                [1, 0, 0, 0, 0],
            ]),
            vertical: crate::util::tests::to_option_bool_2d([
                [0, 1, 1, 1],
                [1, 1, 0, 1],
                [1, 1, 1, 1],
                [1, 1, 1, 1],
                [1, 1, 1, 1],
            ]),
        };
        assert_eq!(ans, expected);
    }

    #[test]
    fn test_sendai_serializer() {
        let problem = problem_for_tests();
        let url = "https://pzprxs.vercel.app/p?sendai/5/5/dj7ej83g14i2g";
        crate::util::tests::serializer_test(problem, url, serialize_problem, deserialize_problem);
    }

    #[test]
    fn test_sendai_large_clues() {
        {
            let borders = graph::InnerGridEdges {
                horizontal: crate::util::tests::to_bool_2d([[0, 0, 0]]),
                vertical: crate::util::tests::to_bool_2d([[0, 0], [0, 0]]),
            };
            let clues = vec![Some(6), None];
            let ans = solve_sendai(&borders, &clues);
            assert!(ans.is_some());
        }

        {
            let borders = graph::InnerGridEdges {
                horizontal: crate::util::tests::to_bool_2d([[0, 0, 0]]),
                vertical: crate::util::tests::to_bool_2d([[0, 0], [0, 0]]),
            };
            let clues = vec![Some(100), None];
            let ans = solve_sendai(&borders, &clues);
            assert!(ans.is_none());
        }
    }
}
