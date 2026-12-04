use std::fs;

pub fn solve() {
    Solution::new("google".into()).run();
    Solution::new("github".into()).run();
}

struct Solution {
    test_name: String,
    its: Vec<String>,
}

impl Solution {
    fn calc(inp: &str) -> usize {
        for pat_len in 1..=inp.len() {
            let mut pat = vec!['?'; pat_len];
            if inp.chars().enumerate().all(|(idx, ch)| {
                let slot = &mut pat[idx % pat_len];
                if ch == '?' || *slot == ch {
                    true
                } else if *slot == '?' {
                    *slot = ch;
                    true
                } else {
                    false
                }
            }) {
                return pat_len;
            }
        }
        0
    }

    pub fn run(&self) -> (usize, usize) {
        // part 1
        let mut res0 = 0;
        for it in self.its.iter() {
            res0 += Self::calc(it);
        }

        // part 2
        let mut st = String::new();
        for it in self.its.iter() {
            st.push_str(it);
        }
        let res1 = Self::calc(&st);

        println!("--- --- --- --- ---");
        println!("Test name: {}", self.test_name);
        println!("Day 04, part 1: {}", res0);
        println!("Day 04, part 2: {}", res1);
        (res0, res1)
    }

    pub fn new(test_name: String) -> Self {
        let its = fs::read_to_string(format!("../data/day04/{}.txt", test_name))
            .expect("cannot read input data")
            .split("\n")
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .map(|x| x.parse::<String>().expect("cannot parse String"))
            .collect();
        Self { test_name, its }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_part1_test0() {
        assert_eq!(Solution::new("test0".into()).run().0, 16);
    }

    #[test]
    fn test_part2_test1() {
        assert_eq!(Solution::new("test1".into()).run().1, 16);
    }
}
