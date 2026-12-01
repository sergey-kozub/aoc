use std::collections::HashMap;

pub fn run(content: &str) {
    let data = content
        .lines()
        .map(|s| s.parse::<i32>().unwrap())
        .collect::<Vec<_>>();

    let mut count = HashMap::new();
    for item in data {
        *count.entry(item).or_insert(0) += 1;
    }
    let mut pairs = count.into_iter().collect::<Vec<_>>();
    pairs.sort_by_key(|x| -x.1);

    let small = pairs.iter().take(3).map(|x| x.0).product::<i32>();
    let large = pairs.iter().rev().take(3).map(|x| x.0).product::<i32>();
    println!("{small} {large}");
}
