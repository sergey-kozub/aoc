use good_lp::*;
use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Obstacle,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Cell {
    fn parse(symbol: char) -> Self {
        match symbol {
            '.' => Cell::Empty,
            '#' => Cell::Obstacle,
            '|' => Cell::Vertical,
            '-' => Cell::Horizontal,
            'J' => Cell::TopLeft,
            'L' => Cell::TopRight,
            '7' => Cell::BottomLeft,
            'F' => Cell::BottomRight,
            _ => panic!(),
        }
    }

    fn from_mask(sides: u8) -> Self {
        // T:1, R:2, B:4, L:8
        match sides {
            5 => Cell::Vertical,
            10 => Cell::Horizontal,
            9 => Cell::TopLeft,
            3 => Cell::TopRight,
            12 => Cell::BottomLeft,
            6 => Cell::BottomRight,
            _ => panic!(),
        }
    }

    fn cost(&self) -> i64 {
        match self {
            Cell::Vertical => 2,
            Cell::Horizontal => 3,
            Cell::BottomRight => 5,
            Cell::BottomLeft => 7,
            Cell::TopRight => 11,
            Cell::TopLeft => 13,
            _ => 0,
        }
    }
}

#[derive(Clone)]
struct Grid {
    cells: Vec<Vec<Cell>>,
    width: usize,
    height: usize,
}

impl Grid {
    fn parse(text: &str) -> Self {
        let cells = text
            .lines()
            .map(|line| line.chars().map(Cell::parse).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        Self {
            width: cells[0].len(),
            height: cells.len(),
            cells,
        }
    }

    fn cost(&self) -> i64 {
        (0..self.height)
            .map(|y| {
                (0..self.width)
                    .map(|x| {
                        let factor = (1 + y + x * 1000) as i64;
                        self.cells[y][x].cost() * factor
                    })
                    .sum::<i64>()
            })
            .sum()
    }

    fn cell_mask(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || x >= self.width as i32 || y < 0 || y >= self.height as i32 {
            return None;
        }
        match self.cells[y as usize][x as usize] {
            Cell::Obstacle => None,
            Cell::Empty => Some(0),
            Cell::Vertical => Some(5),
            Cell::Horizontal => Some(10),
            Cell::BottomRight => Some(6),
            Cell::BottomLeft => Some(12),
            Cell::TopRight => Some(3),
            Cell::TopLeft => Some(9),
        }
    }

    fn conn_masks(&self, x: i32, y: i32) -> (u8, u8) {
        let t = self.cell_mask(x, y - 1);
        let r = self.cell_mask(x + 1, y);
        let b = self.cell_mask(x, y + 1);
        let l = self.cell_mask(x - 1, y);
        let fixed = [
            t.map(|x| (x & 4) >> 2),
            r.map(|x| (x & 8) >> 2),
            b.map(|x| (x & 1) << 2),
            l.map(|x| (x & 2) << 2),
        ]
        .iter()
        .fold(0, |a, b| a | b.unwrap_or(0));
        let free = [(t, 1), (r, 2), (b, 4), (l, 8)]
            .iter()
            .fold(0_u8, |a, b| a | u8::from(matches!(b.0, Some(0))) * b.1);
        (fixed, free)
    }

    fn get_cells(&self, cell: Cell) -> Vec<(i32, i32)> {
        let cells = &self.cells;
        (0..self.height)
            .flat_map(|y| {
                (0..self.width)
                    .filter_map(move |x| (cells[y][x] == cell).then_some((x as i32, y as i32)))
            })
            .collect()
    }

    fn solve(&mut self) -> i64 {
        let mut worklist = self.get_cells(Cell::Empty);
        loop {
            let mut changed = false;
            for idx in (0..worklist.len()).rev() {
                let (x, y) = worklist[idx];
                let (fixed, free) = self.conn_masks(x, y);
                let (b1, b2) = (fixed.count_ones(), free.count_ones());
                if b1 == 2 || b1 + b2 == 2 {
                    let mask = if b1 == 2 { fixed } else { fixed | free };
                    self.cells[y as usize][x as usize] = Cell::from_mask(mask);
                    worklist.swap_remove(idx);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        self.cost()
    }

    fn get_loop(&self, initial: (i32, i32)) -> Vec<(i32, i32)> {
        let mut result = vec![];
        let (mut x, mut y) = initial;
        loop {
            let (mut mask, free) = self.conn_masks(x, y);
            assert_eq!(free, 0);
            if let Some((px, py)) = result.last() {
                let exclude = match (x - px, y - py) {
                    (0, 1) => 1,
                    (-1, 0) => 2,
                    (0, -1) => 4,
                    (1, 0) => 8,
                    _ => panic!(),
                };
                mask &= !exclude;
                assert_eq!(mask.count_ones(), 1);
            }
            result.push((x, y));
            (x, y) = match mask.trailing_zeros() {
                0 => (x, y - 1),
                1 => (x + 1, y),
                2 => (x, y + 1),
                3 => (x - 1, y),
                _ => panic!(),
            };
            if (x, y) == initial {
                break;
            }
        }
        result.push((x, y));
        result
    }

    fn get_loops(&self, cells: &[(i32, i32)]) -> Vec<Vec<(i32, i32)>> {
        let mut results = vec![];
        let mut remaining = cells.iter().cloned().collect::<HashSet<_>>();
        while let Some(&first) = remaining.iter().next() {
            let cycle = self.get_loop(first);
            for pos in cycle.iter().skip(1).cloned() {
                remaining.remove(&pos);
            }
            results.push(cycle);
        }
        results
    }

    fn solve_full(&mut self) -> i64 {
        let mut vars = ProblemVariables::new();
        let mut vars_map = HashMap::<(i32, i32, u8), Variable>::new();
        let mut constraints = Vec::<Constraint>::new();
        let empty = self.get_cells(Cell::Empty);
        let obstacles = self.get_cells(Cell::Obstacle).len();
        let rotate = |n: u8| if n < 4 { n * 4 } else { n / 4 };

        for (x, y) in empty.iter().cloned() {
            let (fixed, free) = self.conn_masks(x, y);
            let has = fixed.count_ones();
            assert!(has == 0 || has == 1);
            let mut expr = Expression::from(0);

            for side in [1, 2, 4, 8] {
                if (free & side) != 0 {
                    let dx = (side == 2) as i32 - (side == 8) as i32;
                    let dy = (side == 4) as i32 - (side == 1) as i32;
                    let key = (x + dx, y + dy, rotate(side));
                    let var = vars.add(variable().binary());
                    if let Some(other) = vars_map.get(&key) {
                        constraints.push((var - *other).eq(0));
                    }
                    vars_map.insert((x, y, side), var);
                    expr += var;
                }
            }
            constraints.push(expr.eq(2 - has));
        }

        loop {
            let solution = vars
                .clone()
                .minimise(0)
                .using(default_solver)
                .with_all(constraints.clone())
                .solve()
                .unwrap();

            let mut copy = self.clone();
            for (x, y) in empty.iter().cloned() {
                let (fixed, free) = self.conn_masks(x, y);
                let mut mask = fixed;
                for side in [1, 2, 4, 8] {
                    if (free & side) != 0 {
                        let var = *vars_map.get(&(x, y, side)).unwrap();
                        let res = solution.value(var) as u8;
                        mask |= res * side;
                    }
                }
                copy.cells[y as usize][x as usize] = Cell::from_mask(mask);
            }

            let cycles = copy.get_loops(&empty);
            if cycles.len() == 1 {
                assert_eq!(cycles[0].len() - 1, self.width * self.height - obstacles);
                self.cells = copy.cells;
                break;
            }
            let sizes = cycles.iter().map(|x| x.len() - 1).collect::<Vec<_>>();
            println!("cycles: {} {:?}", cycles.len(), sizes);

            for cycle in cycles {
                let mut expr = Expression::from(0);
                let is_empty = |x: i32, y: i32| self.cells[y as usize][x as usize] == Cell::Empty;
                let mut total = 0;
                for [a, b] in cycle.array_windows() {
                    if is_empty(a.0, a.1) && is_empty(b.0, b.1) {
                        let side = match (b.0 - a.0, b.1 - a.1) {
                            (0, 1) => 1,
                            (-1, 0) => 2,
                            (0, -1) => 4,
                            (1, 0) => 8,
                            _ => panic!(),
                        };
                        expr += *vars_map.get(&(b.0, b.1, side)).unwrap();
                        total += 1;
                    }
                }
                constraints.push(expr.leq(total - 1));
            }
        }
        self.cost()
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.cells {
            let line = row
                .iter()
                .map(|c| match c {
                    Cell::Empty => '.',
                    Cell::Obstacle => '#',
                    Cell::Vertical => '|',
                    Cell::Horizontal => '-',
                    Cell::TopLeft => 'J',
                    Cell::TopRight => 'L',
                    Cell::BottomLeft => '7',
                    Cell::BottomRight => 'F',
                })
                .collect::<String>();
            write!(f, "{line}\n")?;
        }
        Ok(())
    }
}

pub fn run(content: &str) {
    let mut grid = Grid::parse(content);
    let small = grid.solve();
    let large = grid.solve_full();
    // print!("{grid}");
    println!("{small} {large}");
}
