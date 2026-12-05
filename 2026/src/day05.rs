use std::collections::HashSet;

#[derive(Clone, Debug)]
enum Button {
    Append(u8),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Octal,
    Backspace,
}

impl Button {
    fn parse(text: &str) -> Self {
        if text == "oct" {
            Button::Octal
        } else if text == "bksp" {
            Button::Backspace
        } else if text.starts_with('*') {
            Button::Multiply(text[1..].parse().unwrap())
        } else if text.starts_with('/') {
            Button::Divide(text[1..].parse().unwrap())
        } else if text.contains("->") {
            let (l, r) = text.split_once("->").unwrap();
            let first = |s: &str| s.chars().next().unwrap();
            Button::Replace(first(l), first(r))
        } else {
            Button::Append(text.parse().unwrap())
        }
    }

    fn parse_all(text: &str) -> Vec<Self> {
        text.split(' ')
            .map(|s| Self::parse(s.trim_matches(['[', ']'])))
            .collect()
    }

    fn process(&self, value: u64) -> u64 {
        match self {
            Button::Append(x) => value * 10 + *x as u64,
            Button::Multiply(x) => value * x,
            Button::Divide(x) => value / x,
            Button::Replace(a, b) => value
                .to_string()
                .replace(*a, &b.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", value).parse().unwrap(),
            Button::Backspace => value / 10,
        }
    }
}

fn search(buttons: &[Button], max_depth: Option<usize>, max_size: Option<usize>) -> u64 {
    let mut visited = HashSet::from([0]);
    let mut worklist = vec![0];
    let mut depth = 0;
    while !worklist.is_empty() {
        let mut next = vec![];
        for value in worklist {
            for b in buttons {
                let v = b.process(value);
                if max_size.is_some_and(|n| v.to_string().len() > n) {
                    continue;
                }
                if visited.insert(v) {
                    next.push(v);
                }
            }
        }
        worklist = next;
        depth += 1;
        if max_depth.is_some_and(|d| d == depth) {
            break;
        }
    }
    visited.into_iter().sum()
}

pub fn run(content: &str) {
    let buttons = Button::parse_all(content);
    let small = search(&buttons, Some(3), None);
    let large = search(&buttons, None, Some(4));
    println!("{small} {large}");
}
