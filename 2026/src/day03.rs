use std::collections::HashSet;

struct Grid(Vec<Vec<bool>>);

impl Grid {
    fn width(&self) -> usize {
        self.0[0].len()
    }
    fn height(&self) -> usize {
        self.0.len()
    }

    fn parse(data: &str) -> Self {
        Self(
            data.lines()
                .map(|s| s.chars().map(|c| c == '#').collect())
                .collect(),
        )
    }

    fn squares(&self) -> usize {
        let mut result = 0;
        for y in 0..self.height() - 1 {
            let y_max = self.height() - y;
            for n in 2..=y_max {
                let y2 = y + n - 1;
                let (x_max, over) = self.width().overflowing_sub(n);
                if over {
                    break;
                }
                for x in 0..=x_max {
                    let x2 = x + n - 1;
                    if self.0[y][x] && self.0[y2][x] && self.0[y][x2] && self.0[y2][x2] {
                        result += 1;
                    }
                }
            }
        }
        result
    }

    fn rotated(&self) -> usize {
        let iter = self.0.iter().enumerate();
        let trees = iter
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter_map(move |(x, v)| v.then_some((x as isize, y as isize)))
            })
            .collect::<Vec<_>>();
        let trees_set = HashSet::<(isize, isize)>::from_iter(trees.iter().copied());

        let mut result = 0;
        for i in 0..trees.len() - 1 {
            let (x1, y1) = trees[i];
            for j in (i + 1)..trees.len() {
                let (x2, y2) = trees[j];
                let (dx, dy) = (x2 - x1, y2 - y1);
                let (p3, p4) = ((x1 - dy, y1 + dx), (x2 - dy, y2 + dx));
                if trees_set.contains(&p3) && trees_set.contains(&p4) {
                    result += 1;
                }
            }
        }
        result / 2
    }
}

pub fn run(content: &str) {
    let grid = Grid::parse(content);
    let small = grid.squares();
    let large = grid.rotated();
    println!("{small} {large}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!(Grid::parse("#.#.#\n.....\n#.#.#\n.....\n#.#.#").squares(), 5);
        assert_eq!(Grid::parse("#####\n".repeat(5).trim()).squares(), 30);
    }

    #[test]
    fn large() {
        assert_eq!(Grid::parse("#.###\n.##.#\n##.##\n.#.#.\n.##.#").rotated(), 5);
        assert_eq!(Grid::parse("#######\n".repeat(7).trim()).rotated(), 196);
    }
}
