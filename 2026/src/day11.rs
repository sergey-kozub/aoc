type IntRange = std::ops::RangeInclusive<i64>;

enum Operation {
    Add(i64),
    Sub(i64),
}

enum Condition {
    Less(i64),
    Greater(i64),
}

struct Instruction {
    op: Operation,
    pred: Option<Condition>,
}

impl Instruction {
    fn parse(text: &str) -> Self {
        let parts = text.split(' ').collect::<Vec<_>>();
        assert!(parts.len() == 5 || parts.len() == 9);
        let as_int = |s: &str| s.parse::<i64>().unwrap();
        let op = match parts[3] {
            "+" => Operation::Add(as_int(parts[4])),
            "-" => Operation::Sub(as_int(parts[2])),
            _ => panic!(),
        };
        let pred = (parts.len() == 9).then(|| match parts[7] {
            "<" => Condition::Less(as_int(parts[8])),
            ">" => Condition::Greater(as_int(parts[8])),
            _ => panic!(),
        });
        Self { op, pred }
    }
}

impl Operation {
    fn apply(&self, value: i64) -> i64 {
        match self {
            Operation::Add(x) => value + x,
            Operation::Sub(x) => x - value,
        }
    }

    fn apply_range(&self, range: IntRange) -> IntRange {
        let left = self.apply(*range.start());
        let right = self.apply(*range.end());
        left.min(right)..=left.max(right)
    }
}

impl Condition {
    fn holds(&self, value: i64) -> bool {
        match self {
            Condition::Less(x) => value < *x,
            Condition::Greater(x) => value > *x,
        }
    }

    fn split(&self, range: IntRange) -> [Option<IntRange>; 2] {
        let match_left = self.holds(*range.start());
        let match_right = self.holds(*range.end());
        let (left, right) = if match_left != match_right {
            let (mut lo, mut hi) = (*range.start(), *range.end());
            while lo + 1 < hi {
                let mid = (lo + hi) / 2;
                if self.holds(mid) == match_left {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            (Some(*range.start()..=lo), Some(hi..=*range.end()))
        } else {
            (Some(range), None)
        };
        if match_left {
            [left, right]
        } else {
            [right, left]
        }
    }
}

fn execute(code: &[Instruction], init: i64) -> i64 {
    let mut acc = init;
    for instr in code {
        if let Some(pred) = &instr.pred {
            if !pred.holds(acc) {
                continue;
            }
        }
        acc = instr.op.apply(acc);
    }
    acc
}

fn split_ranges(mut items: Vec<(IntRange, usize)>) -> Vec<(IntRange, usize)> {
    items.sort_by_key(|t| *t.0.start());
    let mut result = Vec::<(IntRange, usize)>::new();
    for (range, count) in items {
        let pos = result.partition_point(|(r, _)| *r.end() < *range.start());
        if pos != result.len() {
            let mut rest = Some(range);
            let part = result.split_off(pos);
            for (r, c) in part {
                if let Some(t) = rest {
                    let lo = (*t.start()).max(*r.start());
                    let hi = (*t.end()).min(*r.end());
                    if *t.start() < lo {
                        result.push((*t.start()..=lo - 1, count));
                    } else if *r.start() < lo {
                        result.push((*r.start()..=lo - 1, c));
                    }
                    result.push((lo..=hi, count + c));
                    rest = None;
                    if *t.end() > hi {
                        rest = Some(hi + 1..=*t.end());
                    } else if *r.end() > hi {
                        result.push((hi + 1..=*r.end(), c));
                    }
                } else {
                    result.push((r, c));
                }
            }
            if let Some(t) = rest {
                result.push((t, count));
            }
        } else {
            result.push((range, count));
        }
    }
    result
}

fn find_all(code: &[Instruction], result: i64) -> usize {
    let mut worklist = vec![(i64::MIN / 2..=i64::MAX / 2, 1)];
    for instr in code {
        let mut next = vec![];
        for (range, count) in worklist {
            if let Some(pred) = &instr.pred {
                let [pass, fail] = pred.split(range);
                if let Some(new) = pass {
                    let upd = instr.op.apply_range(new);
                    next.push((upd, count));
                }
                if let Some(new) = fail {
                    next.push((new, count));
                }
            } else {
                let upd = instr.op.apply_range(range);
                next.push((upd, count));
            }
        }
        worklist = split_ranges(next);
    }
    let mut iter = worklist
        .into_iter()
        .filter_map(|(r, c)| r.contains(&result).then_some(c));
    iter.next().unwrap_or(0)
}

pub fn run(content: &str) {
    let input = content.lines().map(Instruction::parse).collect::<Vec<_>>();
    let small = execute(&input, 2026);
    let large = find_all(&input, 2026);
    println!("{small} {large}");
}
