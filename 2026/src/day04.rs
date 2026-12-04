fn solve(code: &str) -> String {
    'outer: for n in 1..=code.len() {
        let mut data = vec!['?'; n];
        for (i, c) in code.chars().enumerate() {
            if c != '?' {
                if data[i % n] == '?' {
                    data[i % n] = c;
                } else if data[i % n] != c {
                    continue 'outer;
                }
            }
        }
        return data.into_iter().collect();
    }
    code.into()
}

pub fn run(content: &str) {
    let small = content.lines().map(|s| solve(s).len()).sum::<usize>();
    let large = solve(&content.replace('\n', "")).len();
    println!("{small} {large}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!(solve("o??v???y"), "o?yv?");
        assert_eq!(solve("??bg?v??"), "?vbg");
        assert_eq!(solve("??b?????"), "b");
        assert_eq!(solve("???"), "?");
    }

    #[test]
    fn large() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(solve(input), "rrovbrgog?yy?vro");
    }
}
