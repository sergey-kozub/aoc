use z3::{ast::Int, ast::Real, SatResult, Solver};

type Coord = (i32, i32);

#[derive(Debug)]
enum Position {
    Absolute(Coord),
    Relative(String, Coord),
    Between(String, String),
}

impl Position {
    fn parse(text: &str) -> (String, Self) {
        let parts = text.split(' ').collect::<Vec<_>>();
        let get_coord = |s: &str| -> Coord {
            let (l, r) = s.split_once(',').unwrap();
            (l.parse().unwrap(), r.parse().unwrap())
        };
        let position = match parts.len() {
            4 => Position::Absolute(get_coord(parts[3])),
            5 => Position::Relative(parts[4].into(), get_coord(parts[2])),
            6 => Position::Between(parts[3].into(), parts[5].into()),
            _ => panic!(),
        };
        (parts[0].into(), position)
    }
}

struct PointSolver {
    solver: Solver,
}

impl PointSolver {
    fn get_vars(name: &str) -> (Real, Real) {
        let x = Real::new_const(format!("x_{name}"));
        let y = Real::new_const(format!("y_{name}"));
        (x, y)
    }

    fn new(text: &str) -> Self {
        let solver = Solver::new();
        let num = |v: i32| Int::from_i64(v as i64).to_real();
        for (key, pos) in text.lines().map(Position::parse) {
            let (x, y) = Self::get_vars(&key);
            match pos {
                Position::Absolute(c) => {
                    solver.assert(x.eq(num(c.0)));
                    solver.assert(y.eq(num(c.1)));
                }
                Position::Relative(d, c) => {
                    let (dx, dy) = Self::get_vars(&d);
                    solver.assert(x.eq(dx + num(c.0)));
                    solver.assert(y.eq(dy + num(c.1)));
                }
                Position::Between(l, r) => {
                    let (lx, ly) = Self::get_vars(&l);
                    let (rx, ry) = Self::get_vars(&r);
                    solver.assert((x * num(2)).eq(lx + rx));
                    solver.assert((y * num(2)).eq(ly + ry));
                }
            }
        }
        Self { solver }
    }

    fn find(&self, name: &str) -> Option<Coord> {
        match self.solver.check() {
            SatResult::Sat => {
                let model = self.solver.get_model()?;
                let (x, y) = Self::get_vars(name);
                let x_eval = model.eval(&x, false)?.as_rational()?;
                let y_eval = model.eval(&y, false)?.as_rational()?;
                assert!(x_eval.1 == 1 && y_eval.1 == 1);
                Some((x_eval.0 as i32, y_eval.0 as i32))
            },
            _ => None,
        }
    }
}

pub fn run(content: &str) {
    let solver = PointSolver::new(content);
    let small = solver.find("SHOVEL").unwrap();
    let large = solver.find("X").unwrap();
    println!("{small:?} {large:?}");
}
