use std::collections::HashMap;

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

struct Solver {
    input: Vec<(String, Position)>,
    output: HashMap<String, Coord>,
    alias: HashMap<String, Vec<String>>,
}

impl Solver {
    fn new(text: &str) -> Self {
        Self {
            input: text.lines().map(Position::parse).collect(),
            output: HashMap::new(),
            alias: HashMap::new(),
        }
    }

    fn iter_bb<F>(&self, mut callback: F)
    where
        F: FnMut([(&str, &str, &str); 2]),
    {
        for (k1, v1) in &self.input {
            if let Position::Between(l1, r1) = v1 {
                for (k2, v2) in &self.input {
                    if let Position::Between(l2, r2) = v2 {
                        callback([(k1, l1, r1), (k2, l2, r2)]);
                    }
                }
            }
        }
    }

    fn iter_rr<F>(&self, mut callback: F)
    where
        F: FnMut([(&str, &str, Coord); 2]),
    {
        for (k1, v1) in &self.input {
            if let Position::Relative(d1, c1) = v1 {
                for (k2, v2) in &self.input {
                    if let Position::Relative(d2, c2) = v2 {
                        callback([(k1, d1, *c1), (k2, d2, *c2)]);
                    }
                }
            }
        }
    }

    fn add_alias(&mut self, from: String, to: String) {
        let collect = |key: String| {
            let mut group = self.alias.get(&key).cloned().unwrap_or_default();
            group.push(key);
            group
        };
        let (src, dst) = (collect(from), collect(to));
        for key in &src {
            let mut copy = dst.clone();
            copy.retain(|s| !src.contains(s));
            self.alias.entry(key.clone()).or_default().extend(copy);
        }
    }

    fn link(&mut self) {
        let mut add: Vec<(String, String)> = vec![];
        self.iter_bb(|[(k1, l1, r1), (k2, l2, r2)]| {
            if k1 != k2 && ((l1 == l2 && r1 == r2) || (l1 == r2 && r1 == l2)) {
                add.push((k1.into(), k2.into()));
            }
            if l1 != l2 && k1 == k2 && r1 == r2 {
                add.push((l1.into(), l2.into()));
            }
            if r1 != r2 && k1 == k2 && l1 == l2 {
                add.push((r1.into(), r2.into()));
            }
        });
        self.iter_rr(|[(k1, d1, c1), (k2, d2, c2)]| {
            if c1 == c2 && k1 != k2 && d1 == d2 {
                add.push((k1.into(), k2.into()));
            }
            if c1 == c2 && d1 != d2 && k1 == k2 {
                add.push((d1.into(), d2.into()));
            }
        });
        for (k1, k2) in &add {
            self.add_alias(k1.into(), k2.into());
            self.add_alias(k2.into(), k1.into());
        }
    }

    fn get(&self, key: &str) -> Coord {
        if let Some(c) = self.output.get(key) {
            return *c;
        }
        for s in &self.alias[key] {
            if let Some(c) = self.output.get(s) {
                return *c;
            }
        }
        panic!();
    }

    fn process(&mut self) -> bool {
        let mut remove = vec![];
        for (idx, (k, v)) in self.input.iter().enumerate() {
            let has_direct = |s: &String| self.output.contains_key(s);
            let has_indirect = |a: &Vec<String>| a.iter().any(has_direct);
            let has = |s: &String| has_direct(s) || self.alias.get(s).is_some_and(has_indirect);

            let (new_k, new_v) = match v {
                Position::Absolute(c) if !has(k) => (k, *c),
                Position::Relative(d, c) if has(d) && !has(k) => {
                    let p = self.get(d);
                    (k, (p.0 + c.0, p.1 + c.1))
                }
                Position::Relative(d, c) if has(k) && !has(d) => {
                    let p = self.get(k);
                    (d, (p.0 - c.0, p.1 - c.1))
                }
                Position::Between(l, r) if has(l) && has(r) && !has(k) => {
                    let (l, r) = (self.get(l), self.get(r));
                    (k, ((l.0 + r.0) / 2, (l.1 + r.1) / 2))
                }
                Position::Between(l, r) if has(k) && has(r) && !has(l) => {
                    let (m, r) = (self.get(k), self.get(r));
                    (l, (2 * m.0 - r.0, 2 * m.1 - r.1))
                }
                Position::Between(l, r) if has(k) && has(l) && !has(r) => {
                    let (l, m) = (self.get(l), self.get(k));
                    (r, (2 * m.0 - l.0, 2 * m.1 - l.1))
                }
                _ => continue,
            };

            remove.push(idx);
            self.output.insert(new_k.into(), new_v);
        }
        for idx in remove.iter().rev() {
            self.input.swap_remove(*idx);
        }
        !remove.is_empty()
    }
}

pub fn run(content: &str) {
    let mut solver = Solver::new(content);
    solver.link();
    while solver.process() {}
    println!(
        "{} {} {}",
        solver.input.len(),
        solver.output.len(),
        solver.alias.len()
    );
    let small = solver.get("SHOVEL");
    println!("{small:?}");
}
