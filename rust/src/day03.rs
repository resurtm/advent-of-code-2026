use std::{collections::HashSet, fs};

pub fn solve() {
    run("test0");
    // run("google");
    run("github");
}

fn run(test_name: &str) -> (usize, usize) {
    let grid = read_data(test_name);
    let mut seen = HashSet::new();
    let mut rects = HashSet::new();
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if grid[i][j] && !seen.contains(&(i, j)) {
                seen.insert((i, j));
                let imax = grid.len() - 1 - i;
                let jmax = grid[0].len() - 1 - j;
                for n in 1..=imax.min(jmax) {
                    if grid[i][j + n] && grid[i + n][j] && grid[i + n][j + n] {
                        rects.insert(((i, j), (i + n, j + n)));
                    }
                }
            }
        }
    }
    let res0 = rects.len();
    println!("--- --- --- --- ---");
    println!("Test name: {}", test_name);
    println!("Day 03, part 1: {}", res0);
    println!("Day 03, part 2: {}", 0);
    (res0, 0)
}

fn read_data(test_name: &str) -> Vec<Vec<bool>> {
    fs::read_to_string(format!("../data/day03/{}.txt", test_name))
        .expect("cannot read input data")
        .split("\n")
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| x.chars().map(|y| y == '#').collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn test_part1_test0() {
        assert_eq!(run("test0").0, 1);
    }

    #[test]
    fn test_part1_test1() {
        assert_eq!(run("test1").0, 2);
    }

    #[test]
    fn test_part1_test2() {
        assert_eq!(run("test2").0, 5);
    }
}
