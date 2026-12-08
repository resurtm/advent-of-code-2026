use std::fs;

pub fn solve() {
    Solution::new("test0".into()).run();
    // Solution::new("google".into()).run();
    // Solution::new("github".into()).run();
}

struct Solution {
    test_name: String,
    seed: String,
    pw_start: usize,
    pw_len: usize,
}

impl Solution {
    pub fn run(&self) -> (String, String) {
        let res0 = String::new();
        let res1 = String::new();

        dbg!(&self.seed);
        dbg!(&self.pw_start);
        dbg!(&self.pw_len);

        println!("--- --- --- --- ---");
        println!("Test name: {}", self.test_name);
        println!("Day 08, part 1: {:?}", res0);
        println!("Day 08, part 2: {:?}", res1);
        (res0, res1)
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
