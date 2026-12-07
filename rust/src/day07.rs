use std::{
    collections::{HashMap, HashSet},
    fs,
};

pub fn solve() {
    Solution::new("test0".into()).run();
    // Solution::new("google".into()).run();
    // Solution::new("github".into()).run();
}

struct Solution {
    test_name: String,
    its: HashMap<String, HashSet<Pos>>,
}

#[derive(Hash, Eq, PartialEq, Debug)]
enum Pos {
    Exact((isize, isize)),
    Delta(String, (isize, isize)),
    Middle(String, String),
    Noop,
}

impl Solution {
    pub fn run(&self) -> (usize, usize) {
        let res0 = 0;
        let res1 = 0;
        dbg!(&self.its);
        println!("--- --- --- --- ---");
        println!("Test name: {}", self.test_name);
        println!("Day 07, part 1: {}", res0);
        println!("Day 07, part 2: {}", res1);
        (res0, res1)
    }

    pub fn new(test_name: String) -> Self {
        let its = fs::read_to_string(format!("../data/day07/{}.txt", test_name))
            .expect("cannot read input data")
            .split("\n")
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .map(|x| {
                let parts = x.split(' ').collect::<Vec<&str>>();
                if x.contains("at") {
                    let coord = parts[3]
                        .split(',')
                        .map(|y| y.parse::<isize>().expect("non isize coord"))
                        .collect::<Vec<isize>>();
                    (parts[0].into(), Pos::Exact((coord[0], coord[1])))
                } else if x.contains("from") {
                    let coord = parts[2]
                        .split(',')
                        .map(|y| y.parse::<isize>().expect("non isize coord"))
                        .collect::<Vec<isize>>();
                    (
                        parts[0].into(),
                        Pos::Delta(parts[4].into(), (coord[0], coord[1])),
                    )
                } else if x.contains("between") {
                    (
                        parts[0].into(),
                        Pos::Middle(parts[3].into(), parts[5].into()),
                    )
                } else {
                    (String::new(), Pos::Noop)
                }
            })
            .filter(|x| !matches!(x.1, Pos::Noop))
            .fold(HashMap::new(), |mut acc, x| {
                acc.entry(x.0).or_insert_with(HashSet::new).insert(x.1);
                acc
            });
        Self { test_name, its }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_part1_test0() {
        assert_eq!(Solution::new("test0".into()).run().0, 6);
    }
}
