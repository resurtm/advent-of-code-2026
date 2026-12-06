use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map::Entry},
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
        let starts: Vec<usize> = self.its.keys().copied().collect();
        for start in starts {
            for (it, dist) in self.dist(start) {
                self.max
                    .entry(it)
                    .and_modify(|e| *e = (*e).max(dist))
                    .or_insert(dist);
            }
        }
        self.max
            .iter()
            .fold((0, usize::MAX), |(center, max), (&it, &dist)| {
                if dist < max {
                    (it, dist)
                } else {
                    (center, max)
                }
            })
            .0
    }

    fn dist(&self, start: usize) -> HashMap<usize, usize> {
        let (mut dist, mut q) = (HashMap::new(), VecDeque::new());
        dist.insert(start, 0);
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            let next = dist[&u] + 1;
            for &it in &self.its[&u] {
                if let Entry::Vacant(e) = dist.entry(it) {
                    e.insert(next);
                    q.push_back(it);
                }
            }
        }
        dist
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
