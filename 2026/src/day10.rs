use std::collections::{HashSet, VecDeque};
use std::fmt;

type Coord = (usize, usize);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct PackedCoord(u128);

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Space,
    Wall,
    Robot,
    Shelter,
}

struct Grid {
    cells: Vec<Vec<Cell>>,
    size: Coord,
    robot: Coord,
    shelter: Coord,
}

struct Problem {
    grids: Vec<Grid>,
}

impl PackedCoord {
    fn from(bits: u32, data: &Vec<Coord>) -> Self {
        let mut result = Self(0);
        for (k, v) in data.iter().enumerate() {
            result.set(bits, k as u32, *v);
        }
        result
    }

    fn get(&self, bits: u32, idx: u32) -> Coord {
        let data = (self.0 >> (idx * bits * 2)) as usize;
        let mask = (1 << bits) - 1;
        ((data >> bits) & mask, data & mask)
    }

    fn set(&mut self, bits: u32, idx: u32, (x, y): Coord) {
        let part = ((x << bits) | y) as u128;
        self.0 |= part << (idx * bits * 2);
    }
}

impl Grid {
    fn new(mut cells: Vec<Vec<Cell>>) -> Self {
        let (width, height) = (cells[0].len(), cells.len());
        let mut take = |cell: Cell| {
            let mut iter = (0..height).flat_map(|y| {
                let cells = &cells;
                (0..width).filter_map(move |x| (cells[y][x] == cell).then_some((x, y)))
            });
            let (x, y) = iter.next().unwrap();
            cells[y][x] = Cell::Space;
            (x, y)
        };
        let robot = take(Cell::Robot);
        let shelter = take(Cell::Shelter);
        Self {
            cells,
            size: (width, height),
            robot,
            shelter,
        }
    }

    fn solve(&self) -> Option<usize> {
        let mut visited = HashSet::from([self.robot]);
        let mut worklist = VecDeque::from([(self.robot, 0)]);
        while let Some(((x, y), step)) = worklist.pop_front() {
            if (x, y) == self.shelter {
                return Some(step);
            }
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if self.cells[ny][nx] == Cell::Space && visited.insert((nx, ny)) {
                    worklist.push_back(((nx, ny), step + 1));
                }
            }
        }
        None
    }
}

impl Problem {
    fn parse(text: &str) -> Self {
        let data = text
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '.' => Cell::Space,
                        '#' => Cell::Wall,
                        '@' => Cell::Robot,
                        'S' => Cell::Shelter,
                        _ => panic!(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let seams = (0..data[0].len())
            .filter(|&x| data.iter().all(|a| a[x] == Cell::Wall))
            .collect::<Vec<_>>();
        let grids = seams
            .array_windows()
            .map(|&[l, r]| {
                let cells = data
                    .iter()
                    .map(|a| a[l..r + 1].to_vec())
                    .collect::<Vec<_>>();
                Grid::new(cells)
            })
            .collect();
        Self { grids }
    }

    fn parse_all(text: &str) -> Vec<Self> {
        let parts = text.split("\n\n").collect::<Vec<_>>();
        parts.into_iter().map(Self::parse).collect()
    }

    fn solve(&self) -> usize {
        self.grids.iter().filter_map(|g| g.solve()).sum()
    }

    fn solve_hard(&self) -> Option<usize> {
        let grids = &self.grids;
        let wmax = grids.iter().map(|g| g.size.0).max().unwrap();
        let bits = wmax.max(grids[0].size.1).ilog2() + 1;
        let start = PackedCoord::from(bits, &grids.iter().map(|g| g.robot).collect());
        let end = PackedCoord::from(bits, &grids.iter().map(|g| g.shelter).collect());

        let mut visited = HashSet::from([start]);
        let mut worklist = VecDeque::from([(start, 0)]);
        while let Some((pack, step)) = worklist.pop_front() {
            if pack == end {
                println!("steps: {step}");
                return Some(step);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let mut pos = PackedCoord(0);
                for (idx, grid) in grids.iter().enumerate() {
                    let (mut x, mut y) = pack.get(bits, idx as u32);
                    let nx = (x as isize + dx) as usize;
                    let ny = (y as isize + dy) as usize;
                    if grid.cells[ny][nx] == Cell::Space {
                        (x, y) = (nx, ny);
                    }
                    pos.set(bits, idx as u32, (x, y));
                }
                if !visited.contains(&pos) {
                    visited.insert(pos);
                    worklist.push_back((pos, step + 1));
                }
            }
        }
        None
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.size.1 {
            let line = (0..self.size.0)
                .map(|x| {
                    if self.cells[y][x] == Cell::Wall {
                        '#'
                    } else if (x, y) == self.robot {
                        '@'
                    } else if (x, y) == self.shelter {
                        'S'
                    } else {
                        '.'
                    }
                })
                .collect::<String>();
            write!(f, "{line}\n")?;
        }
        Ok(())
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (idx, grid) in self.grids.iter().enumerate() {
            write!(f, "{}{grid}", if idx != 0 { "\n" } else { "" })?;
        }
        Ok(())
    }
}

pub fn run(content: &str) {
    let problems = Problem::parse_all(content);
    let small = problems.iter().map(|p| p.solve()).product::<usize>();
    let large = problems
        .iter()
        .filter_map(|p| p.solve_hard())
        .product::<usize>();
    println!("{small} {large}");
}
