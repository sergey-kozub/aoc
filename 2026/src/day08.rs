fn find_str(seed: &str, start: usize, size: usize) -> String {
    let mut data = seed.to_string().into_bytes();
    let mut step = 0;
    while data.len() < start + size {
        step += 1;
        for i in (0..step).rev() {
            data.push(data[step + i - 1]);
        }
    }
    String::from_utf8((&data[start..start + size]).to_vec()).unwrap()
}

fn solve(seed: &str, start: usize, size: usize) -> String {
    let mut steps = 0;
    let mut acc = seed.len();
    while acc < start + size {
        steps += 1;
        acc += steps;
    }
    let mut data = vec![];
    for pos in start..start + size {
        let (mut i, mut n) = (pos, acc);
        for j in (1..=steps).rev() {
            n -= j;
            if i >= n {
                let m = i - n;
                i = j * 2 - m - 2;
            }
        }
        assert_eq!(n, seed.len());
        data.push(seed.as_bytes()[i]);
    }
    String::from_utf8(data).unwrap()
}

pub fn run(content: &str) {
    let lines = content.lines().collect::<Vec<_>>();
    let seed = lines[0].rsplit_once(' ').unwrap().1;
    let start: usize = lines[1].rsplit_once(' ').unwrap().1.parse().unwrap();
    let size: usize = lines[2].rsplit_once(' ').unwrap().1.parse().unwrap();
    let small = find_str(seed, start - 1, size);
    let large = solve(seed, 100_000_000_000_000 + start - 1, size);
    println!("{small} {large}");
}
