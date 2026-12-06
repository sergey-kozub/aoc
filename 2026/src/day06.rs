use std::collections::{HashMap, HashSet};
use std::fmt;

struct Grid {
    wires: Vec<Vec<usize>>,
    cells: Vec<Option<(i32, i32)>>,
    lookup: HashMap<(i32, i32), usize>,
}

impl Grid {
    fn parse(text: &str) -> Self {
        let mut wires = vec![];
        let mut add = |from: usize, to: usize| {
            if wires.len() <= from {
                wires.resize(from + 1, vec![]);
            }
            wires[from].push(to);
        };
        for line in text.lines() {
            let (l, r) = line.split_once('-').unwrap();
            let a = l.parse::<usize>().unwrap();
            for s in r.split(',') {
                let b = s.parse::<usize>().unwrap();
                add(a, b);
                add(b, a);
            }
        }
        Self {
            cells: vec![None; wires.len()],
            wires,
            lookup: HashMap::new(),
        }
    }

    fn fix(&mut self, item: usize, pos: (i32, i32)) {
        self.cells[item] = Some(pos);
        self.lookup.insert(pos, item);
    }

    fn fix4(&mut self, p: [usize; 4], init: bool) -> bool {
        let (mut px, mut py) = (vec![], vec![]);
        let mut missing = vec![];
        for i in p {
            if init && px.len() < 2 {
                self.fix(i, (px.len() as i32, 0));
            }
            if let Some((x, y)) = self.cells[i] {
                if !px.contains(&x) {
                    px.push(x);
                }
                if !py.contains(&y) {
                    py.push(y);
                }
            } else {
                missing.push(i);
            }
        }
        if missing.len() == 2 && px.len() + py.len() == 3 {
            let dx = (px.len() == 1).then(|| {
                let occupied = py
                    .iter()
                    .any(|&y| self.lookup.contains_key(&(px[0] + 1, y)));
                1 - 2 * occupied as i32
            });
            let dy = (py.len() == 1).then(|| {
                let occupied = px
                    .iter()
                    .any(|&x| self.lookup.contains_key(&(x, py[0] + 1)));
                1 - 2 * occupied as i32
            });
            let plan = missing
                .into_iter()
                .map(|i| {
                    let adj = self.wires[i]
                        .iter()
                        .filter_map(|j| if p.contains(j) { self.cells[*j] } else { None })
                        .collect::<Vec<_>>();
                    (i, adj[0].0 + dx.unwrap_or(0), adj[0].1 + dy.unwrap_or(0))
                })
                .collect::<Vec<_>>();
            for (i, x, y) in plan {
                self.fix(i, (x, y));
            }
            return true;
        }
        if missing.len() == 1 {
            let mut set = HashSet::from([
                (px[0], py[0]),
                (px[1], py[0]),
                (px[0], py[1]),
                (px[1], py[1]),
            ]);
            for i in p {
                if let Some((x, y)) = self.cells[i] {
                    set.remove(&(x, y));
                }
            }
            self.fix(missing[0], set.into_iter().next().unwrap());
        }
        false
    }

    fn fixn(&mut self) {
        let mut first = true;
        loop {
            let mut changed = false;
            for k in 0..self.wires.len() {
                let size = self.wires[k].len();
                if size < 2 {
                    continue;
                }
                for i in 0..size - 1 {
                    for j in i + 1..size {
                        let (m, n) = (self.wires[k][i], self.wires[k][j]);
                        let mut set = self.wires[m]
                            .iter()
                            .filter(|j| self.wires[n].contains(j))
                            .collect::<HashSet<_>>();
                        set.remove(&k);
                        if !set.is_empty() {
                            assert_eq!(set.len(), 1);
                            let p = *set.into_iter().next().unwrap();
                            changed |= self.fix4([k, m, n, p], first);
                            first = false;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    fn corners(&self) -> ((i32, i32), (i32, i32)) {
        let xmin = self.lookup.keys().map(|k| k.0).min().unwrap();
        let xmax = self.lookup.keys().map(|k| k.0).max().unwrap();
        let ymin = self.lookup.keys().map(|k| k.1).min().unwrap();
        let ymax = self.lookup.keys().map(|k| k.1).max().unwrap();
        ((xmin, ymin), (xmax, ymax))
    }

    fn center(&self) -> (i32, i32) {
        let ((xmin, ymin), (xmax, ymax)) = self.corners();
        ((xmin + xmax) / 2, (ymin + ymax) / 2)
    }

    fn mutate(&self, pos: (i32, i32), flip_x: bool, flip_y: bool, rotate: bool) -> (i32, i32) {
        let (mut x, mut y) = pos;
        if flip_x {
            x = -x;
        }
        if flip_y {
            y = -y;
        }
        if rotate {
            (x, y) = (y, x);
        }
        (x, y)
    }

    fn align(&self, target: usize, fixed: [(i32, i32); 3]) -> Option<(i32, i32)> {
        for flip_x in [false, true] {
            for flip_y in [false, true] {
                for rotate in [false, true] {
                    let set = fixed
                        .iter()
                        .enumerate()
                        .map(|(k, v)| {
                            let pos = self.cells[k + 1].unwrap();
                            let (x, y) = self.mutate(pos, flip_x, flip_y, rotate);
                            (v.0 - x, v.1 - y)
                        })
                        .collect::<HashSet<_>>();
                    if set.len() == 1 {
                        let pos = self.cells[target].unwrap();
                        let (x, y) = self.mutate(pos, flip_x, flip_y, rotate);
                        let (dx, dy) = set.into_iter().next().unwrap();
                        return Some((x + dx, y + dy));
                    }
                }
            }
        }
        None
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ((xmin, ymin), (xmax, ymax)) = self.corners();
        for y in ymin..=ymax {
            let line = (xmin..=xmax)
                .map(|x| {
                    self.lookup
                        .get(&(x, y))
                        .map(|&t| char::from_digit(t as u32 % 10, 10).unwrap())
                        .unwrap_or(' ')
                })
                .collect::<String>();
            writeln!(f, "{line}")?;
        }
        Ok(())
    }
}

pub fn run(content: &str) {
    let mut grid = Grid::parse(content);
    grid.fixn();
    let small = grid.lookup.get(&grid.center()).unwrap();
    let large = grid.align(2026, [(47, 30), (29, 59), (56, 35)]).unwrap();
    println!("{small} {large:?}");
}
