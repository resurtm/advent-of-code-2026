use std::{collections::HashSet, fs};

pub fn solve() {
    run("google");
    run("github");
}

fn run(test_name: &str) -> (usize, usize) {
    let grid = read_data(test_name);
    let res0 = run_part1(&grid);
    let res1 = run_part2(&grid);
    println!("--- --- --- --- ---");
    println!("Test name: {}", test_name);
    println!("Day 03, part 1: {}", res0);
    println!("Day 03, part 2: {}", res1);
    (res0, res1)
}

fn run_part2(grid: &[Vec<bool>]) -> usize {
    let mut seen = HashSet::new();
    let mut rects = HashSet::new();
    for i in 0..grid.len() as isize {
        for j in 0..grid[0].len() as isize {
            if grid[i as usize][j as usize] && !seen.contains(&(i, j)) {
                seen.insert((i, j));
                for x in 0..grid.len() as isize - i {
                    for y in 1..grid[0].len() as isize - j {
                        let (rx, ry) = (-y, x);
                        if i + x < 0
                            || j + y < 0
                            || i + rx < 0
                            || j + ry < 0
                            || i + x + rx < 0
                            || j + y + ry < 0
                        {
                            continue;
                        }
                        if i + x >= grid.len() as isize
                            || j + y >= grid[0].len() as isize
                            || i + rx >= grid.len() as isize
                            || j + ry >= grid[0].len() as isize
                            || i + x + rx >= grid.len() as isize
                            || j + y + ry >= grid[0].len() as isize
                        {
                            continue;
                        }
                        if grid[(i + x) as usize][(j + y) as usize]
                            && grid[(i + rx) as usize][(j + ry) as usize]
                            && grid[(i + x + rx) as usize][(j + y + ry) as usize]
                        {
                            rects.insert((
                                (i, j),
                                (i + x, j + y),
                                (i + rx, j + ry),
                                (i + x + rx, j + y + ry),
                            ));
                        }
                    }
                }
            }
        }
    }
    rects.len()
}

fn run_part1(grid: &[Vec<bool>]) -> usize {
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
    rects.len()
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

    #[test]
    fn test_part2_test0() {
        assert_eq!(run("test0").1, 5);
    }

    #[test]
    fn test_part2_test3() {
        assert_eq!(run("test3").1, 1);
    }

    #[test]
    fn test_part2_test4() {
        assert_eq!(run("test4").1, 6);
    }

    #[test]
    fn test_part2_test5() {
        assert_eq!(run("test5").1, 1);
    }
}
