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
    fn parse(symbol: char) -> Cell {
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

    fn cell_mask(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || x >= self.width as i32 || y < 0 || y >= self.height as i32 {
            return None;
        }
        let cell = self.cells[y as usize][x as usize];
        // T:1, R:2, B:4, L:8
        match cell {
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

    fn solve(&mut self) {
        let cells = &self.cells;
        let mut worklist = (0..self.height)
            .flat_map(|y| {
                (0..self.width).filter_map(move |x| (cells[y][x] == Cell::Empty).then_some((x, y)))
            })
            .collect::<Vec<_>>();
        loop {
            let mut changed = false;
            for idx in (0..worklist.len()).rev() {
                let (x, y) = worklist[idx];
                let (fixed, free) = self.conn_masks(x as i32, y as i32);
                let (b1, b2) = (fixed.count_ones(), free.count_ones());
                if b1 == 2 || b1 + b2 == 2 {
                    let mask = if b1 == 2 { fixed } else { fixed | free };
                    self.cells[y][x] = match mask {
                        5 => Cell::Vertical,
                        10 => Cell::Horizontal,
                        9 => Cell::TopLeft,
                        3 => Cell::TopRight,
                        12 => Cell::BottomLeft,
                        6 => Cell::BottomRight,
                        _ => panic!(),
                    };
                    worklist.swap_remove(idx);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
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
    grid.solve();
    let small = grid.cost();
    println!("{small}");
}
