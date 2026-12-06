use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

pub fn solve() {
    Solution::new("google".into()).run();
    Solution::new("github".into()).run();
}

struct Solution {
    test_name: String,
    its: HashMap<usize, HashSet<usize>>,
    max: HashMap<usize, usize>,
}

impl Solution {
    pub fn run(&mut self) -> (usize, usize) {
        let res0 = self.bfs();
        let res1 = 0;
        println!("--- --- --- --- ---");
        println!("Test name: {}", self.test_name);
        println!("Day 06, part 1: {}", res0);
        println!("Day 06, part 2: {}", res1);
        (res0, res1)
    }

    fn bfs(&mut self) -> usize {
        for start in self.its.keys() {
            let mut viz = HashSet::new();
            viz.insert(*start);

            let mut q = VecDeque::new();
            for &it in self.its[start].iter() {
                viz.insert(it);
                q.push_back(it);
            }
            let mut level = 1usize;

            loop {
                let mut qn = VecDeque::new();

                for curr in q.iter() {
                    self.max
                        .entry(*curr)
                        .and_modify(|e| {
                            *e = (*e).max(level);
                        })
                        .or_insert(level);

                    for &it in self.its[curr].iter() {
                        if !viz.contains(&it) {
                            viz.insert(it);
                            qn.push_back(it);
                        }
                    }
                }

                if qn.is_empty() {
                    break;
                }

                q = qn;
                level += 1;
            }
        }

        let (mut center, mut max) = (0, usize::MAX);
        for (&i, &x) in self.max.iter() {
            if x < max {
                center = i;
                max = x;
            }
        }
        center
    }

    pub fn new(test_name: String) -> Self {
        let inp = fs::read_to_string(format!("../data/day06/{}.txt", test_name))
            .expect("cannot read input data")
            .split("\n")
            .map(|x| x.trim())
            .filter(|x| !x.is_empty())
            .map(|x| {
                let parts = x.split('-').collect::<Vec<&str>>();
                (
                    parts[0].parse::<usize>().expect("invalid source light"),
                    parts[1]
                        .split(',')
                        .map(|y| y.parse::<usize>().expect("invalid target light"))
                        .collect::<HashSet<usize>>(),
                )
            })
            .collect::<HashMap<usize, HashSet<usize>>>();
        let mut its = inp.clone();
        for (&i, x) in inp.iter() {
            for &y in x.iter() {
                its.entry(y).or_default().insert(i);
            }
        }
        Self {
            test_name,
            its,
            max: HashMap::new(),
        }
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
