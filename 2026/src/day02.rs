const PATTERN: &str = "oygbvr";

fn distance(from: char, to: char) -> usize {
    let p1 = PATTERN.find(from).unwrap();
    let p2 = PATTERN.find(to).unwrap();
    let n = if p1 >= p2 { PATTERN.len() } else { 0 };
    n + p2 - p1
}

fn travel(path: &str) -> usize {
    path.chars()
        .fold((0, 'r'), |(n, p), c| (n + distance(p, c), c))
        .0
}

fn travel_far(path: &str) -> usize {
    let groups = PATTERN.chars().rev().filter_map(|c| {
        let count = path.chars().filter(|x| *x == c).count();
        (count != 0).then_some((c, count))
    });
    let dist = groups
        .fold((0, 'r'), |(n, p), (c, m)| {
            (n + distance(p, c) + (m - 1) * PATTERN.len(), c)
        })
        .0;
    dist
}

pub fn run(content: &str) {
    let small = travel(content);
    let large = travel_far(content);
    println!("{small} {large}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!(travel("obbvb"), 16);
        assert_eq!(travel("roygbv"), 11);
        assert_eq!(travel("vbgyor"), 30);
        assert_eq!(travel("vvvvvv"), 35);
    }

    #[test]
    fn large() {
        assert_eq!(travel_far("rybryb"), 32);
        assert_eq!(travel_far("vrvbvg"), 33);
        assert_eq!(travel_far("groovyyoyo"), 55);
        assert_eq!(travel_far("roygbvroygbvroygbv"), 103);
    }
}
