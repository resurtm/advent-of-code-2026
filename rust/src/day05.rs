use std::{collections::HashSet, fs};

pub fn solve() {
    Solution::new("google".into()).run();
    Solution::new("github".into()).run();
}

struct Solution {
    test_name: String,
    its: Vec<String>,
    combs: HashSet<usize>,
}

impl Solution {
    fn btn_push(&mut self, level: usize, val: usize) {
        self.combs.insert(val);
        if level >= 3 {
            return;
        }
        for idx in 0..self.its.len() {
            let it = &self.its[idx];
            let head = it.chars().nth(0).unwrap_or('_');
            if head == '*' {
                self.btn_push(
                    level + 1,
                    val * it
                        .trim_prefix("*")
                        .parse::<usize>()
                        .expect("invalid * button"),
                );
            } else if head == '/' {
                self.btn_push(
                    level + 1,
                    val / it
                        .trim_prefix("/")
                        .parse::<usize>()
                        .expect("invalid / button"),
                );
            } else if it.chars().nth(1).unwrap_or('_') == '-'
                && it.chars().nth(2).unwrap_or('_') == '>'
            {
                let parts = it.split("->").collect::<Vec<&str>>();
                self.btn_push(
                    level + 1,
                    val.to_string()
                        .replace(parts[0], parts[1])
                        .parse::<usize>()
                        .expect("invalid -> button"),
                );
            } else if it == "oct" {
                self.btn_push(
                    level + 1,
                    format!("{:o}", val)
                        .parse::<usize>()
                        .expect("invalid oct button"),
                );
            } else if it == "bksp" {
                let mut rem = val.to_string();
                if rem != "0" {
                    rem.pop();
                }
                self.btn_push(
                    level + 1,
                    if rem.is_empty() {
                        0
                    } else {
                        rem.parse::<usize>().expect("invalid bksp button")
                    },
                );
            } else {
                let mut add = val.to_string();
                if add == "0" {
                    add.pop();
                }
                add.push_str(it);
                self.btn_push(level + 1, add.parse::<usize>().expect("invalid num button"));
            }
        }
    }

    pub fn run(&mut self) -> (usize, usize) {
        self.btn_push(0, 0);
        let res0 = self.combs.iter().sum::<usize>();
        let res1 = 0;
        println!("--- --- --- --- ---");
        println!("Test name: {}", self.test_name);
        println!("Day 05, part 1: {}", res0);
        println!("Day 05, part 2: {}", res1);
        (res0, res1)
    }

    pub fn new(test_name: String) -> Self {
        let its = fs::read_to_string(format!("../data/day05/{}.txt", test_name))
            .expect("cannot read input data")
            .split(" ")
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .map(|x| x.trim_prefix("[").trim_suffix("]"))
            .map(|x| x.parse::<String>().expect("cannot parse String"))
            .collect();
        Self {
            test_name,
            its,
            combs: HashSet::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_part1_test0() {
        assert_eq!(Solution::new("test0".into()).run().0, 4268);
    }
}
