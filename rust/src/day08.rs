use std::fs;

pub fn solve() {
    // Solution::new("test0".into()).run();
    Solution::new("google".into()).run();
    Solution::new("github".into()).run();
}

struct Solution {
    test_name: String,
    seed: String,
    pw_start: usize,
    pw_len: usize,
}

impl Solution {
    pub fn run(&self) -> (String, String) {
        let res0 = self.part1();
        let res1 = String::new();
        println!("--- --- --- --- ---");
        println!("Test name: {}", self.test_name);
        println!("Day 08, part 1: {}", res0);
        println!("Day 08, part 2: {}", res1);
        (res0, res1)
    }

    fn part1(&self) -> String {
        let mut pw = self.seed.clone();
        let mut step = 0;
        while pw.len() < self.pw_start + self.pw_len {
            let curr = &pw[step..2 * step + 1];
            let curr = curr.chars().rev().collect::<String>();
            pw.push_str(&curr);
            step += 1;
        }
        pw[self.pw_start - 1..self.pw_start - 1 + self.pw_len].into()
    }

    pub fn new(test_name: String) -> Self {
        let (mut seed, mut pw_start, mut pw_len) = (String::new(), 0, 0);
        fs::read_to_string(format!("../data/day08/{}.txt", test_name))
            .expect("cannot read input data")
            .split("\n")
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .for_each(|x| {
                let parts = x.split(' ').collect::<Vec<&str>>();
                if x.contains("Seed:") {
                    seed = parts[1].into();
                } else if x.contains("Password start:") {
                    pw_start = parts[2].parse().expect("invalid pw start");
                } else if x.contains("Password length:") {
                    pw_len = parts[2].parse().expect("invalid pw len");
                }
            });
        Self {
            test_name,
            seed,
            pw_start,
            pw_len,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_part1_test0() {
        assert_eq!(Solution::new("test0".into()).run().0, "dceacbed");
    }
}
