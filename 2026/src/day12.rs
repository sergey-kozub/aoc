use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;

type Coord = (usize, usize);
type PathMap = HashMap<(char, Direction, Direction), usize>;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Empty,
    Wall,
}

struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<Cell>>,
    size: usize,
}

struct Problem {
    rooms: HashMap<char, Room>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Direction {
    Top,
    Right,
    Bottom,
    Left,
}

impl Direction {
    fn reverse(&self) -> Self {
        match self {
            Direction::Top => Direction::Bottom,
            Direction::Right => Direction::Left,
            Direction::Bottom => Direction::Top,
            Direction::Left => Direction::Right,
        }
    }

    fn list() -> [Self; 4] {
        [
            Direction::Top,
            Direction::Right,
            Direction::Bottom,
            Direction::Left,
        ]
    }
}

impl Room {
    fn parse(text: &str) -> Self {
        let parts = text.split("\n\n").collect::<Vec<_>>();
        let name = parts[0].split('"').nth(1).unwrap().chars().next().unwrap();
        let recursive = parts[1]
            .lines()
            .map(|line| line.chars().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mundane = parts[2]
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '.' => Cell::Empty,
                        '#' => Cell::Wall,
                        _ => panic!(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let size = recursive.len();
        assert_eq!(mundane.len(), size);

        assert_eq!(size % 2, 1);
        let (mid, end) = (size / 2, size - 1);
        for i in 0..size {
            let expect = if i == mid { Cell::Empty } else { Cell::Wall };
            assert_eq!(mundane[0][i], expect);
            assert_eq!(mundane[i][0], expect);
            assert_eq!(mundane[end][i], expect);
            assert_eq!(mundane[i][end], expect);
        }

        Self {
            name,
            recursive,
            mundane,
            size,
        }
    }

    fn parse_all(text: &str) -> Problem {
        let items = text.split("\n\n\n").map(Self::parse).collect::<Vec<_>>();
        assert!(items.iter().all(|r| r.size == items[0].size));
        let rooms = items.into_iter().map(|r| (r.name, r)).collect();
        Problem { rooms }
    }

    fn boundary(&self, dir: Direction) -> Coord {
        let (mid, end) = (self.size / 2, self.size - 1);
        match dir {
            Direction::Top => (mid, 0),
            Direction::Right => (end, mid),
            Direction::Bottom => (mid, end),
            Direction::Left => (0, mid),
        }
    }

    fn get_adjacent(&self, (x, y): Coord) -> Vec<(Direction, Coord)> {
        [
            (x > 0).then(|| (Direction::Left, (x - 1, y))),
            (x < self.size - 1).then(|| (Direction::Right, (x + 1, y))),
            (y > 0).then(|| (Direction::Top, (x, y - 1))),
            (y < self.size - 1).then(|| (Direction::Bottom, (x, y + 1))),
        ]
        .into_iter()
        .filter_map(|t| t)
        .collect()
    }

    fn solve_mundane(&self, start: Direction, end: Direction) -> Option<usize> {
        let (b_start, b_end) = (self.boundary(start), self.boundary(end));
        let mut visited = HashSet::from([b_start]);
        let mut worklist = VecDeque::from([(b_start, 0)]);
        while let Some((pos, step)) = worklist.pop_front() {
            if pos == b_end {
                return Some(step);
            }
            for (_, adj) in self.get_adjacent(pos) {
                if self.mundane[adj.1][adj.0] == Cell::Empty && visited.insert(adj) {
                    worklist.push_back((adj, step + 1));
                }
            }
        }
        None
    }

    fn solve_recursive(&self, start: Direction, end: Direction, paths: &PathMap) -> Option<usize> {
        let (b_start, b_end) = (self.boundary(start), self.boundary(end));
        let b_pos = |c: Coord, i: usize| {
            if c.0 == self.size / 2 {
                (i, c.1)
            } else {
                (c.0, i)
            }
        };
        let ends = (0..self.size)
            .map(|i| b_pos(b_end, i))
            .collect::<HashSet<_>>();

        let iter = (0..self.size).filter_map(|i| {
            let init = b_pos(b_start, i);
            let mut visited = HashMap::from([((init, start), 0)]);
            let mut worklist = VecDeque::from([(init, start, 0)]);
            let mut best = None;
            while let Some((pos, from, step)) = worklist.pop_front() {
                let name = self.recursive[pos.1][pos.0];
                if ends.contains(&pos) {
                    if let Some(cost) = paths.get(&(name, from, end)) {
                        let full = step + *cost;
                        if best.is_none_or(|v| full < v) {
                            best = Some(full);
                            continue;
                        }
                    }
                }
                for (dir, adj) in self.get_adjacent(pos) {
                    if let Some(cost) = paths.get(&(name, from, dir)) {
                        let (key, full) = (dir.reverse(), step + *cost + 1);
                        if visited.get(&(adj, key)).is_none_or(|&v| full < v) {
                            visited.insert((adj, key), full);
                            worklist.push_back((adj, key, full));
                        }
                    }
                }
            }
            best
        });
        iter.min()
    }
}

impl Problem {
    fn build_paths<F>(&self, compute: F) -> PathMap
    where
        F: Fn(&Room, Direction, Direction) -> Option<usize>,
    {
        let mut paths = PathMap::new();
        for (name, room) in self.rooms.iter() {
            for from in Direction::list() {
                for to in Direction::list() {
                    if from != to {
                        if let Some(cost) = compute(room, from, to) {
                            paths.insert((*name, from, to), cost);
                        }
                    }
                }
            }
        }
        paths
    }

    fn initial(&self) -> &Room {
        self.rooms.get(&'T').unwrap()
    }

    fn solve(&self, paths: &PathMap) -> usize {
        self.initial()
            .solve_recursive(Direction::Left, Direction::Right, paths)
            .unwrap()
    }

    fn solve_recursive(&self, count: usize) -> usize {
        let mut paths = self.build_paths(|r, s, d| r.solve_mundane(s, d));
        for _ in 0..count {
            paths = self.build_paths(|r, s, d| r.solve_recursive(s, d, &paths));
        }
        self.solve(&paths)
    }
}

impl fmt::Display for Room {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.size {
            let line = (0..self.size)
                .map(|x| {
                    (self.mundane[y][x] == Cell::Wall)
                        .then_some('#')
                        .unwrap_or('.')
                })
                .collect::<String>();
            write!(f, "{line}\n")?;
        }
        Ok(())
    }
}

pub fn run(content: &str) {
    let problem = Room::parse_all(content);
    println!("{:?}", problem.solve_recursive(8));
}
