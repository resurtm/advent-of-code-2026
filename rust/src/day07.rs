use nalgebra::{DMatrix, DVector};
use std::{collections::HashMap, fs};

pub fn solve() {
    Solution::new("google".into()).run();
    Solution::new("github".into()).run();
}

struct Solution {
    test_name: String,
    its: HashMap<String, Vec<Pos>>,
    pos: HashMap<String, (isize, isize)>,
}

#[derive(Hash, Eq, PartialEq, Debug, Clone)]
enum Pos {
    Exact((isize, isize)),
    Delta(String, (isize, isize)),
    Middle(String, String),
    Noop,
}

impl Solution {
    pub fn run(&mut self) -> ((isize, isize), (isize, isize)) {
        self.dfs("SHOVEL");
        let res0 = self.pos["SHOVEL"];
        let res1 = self.linear("X").unwrap_or((0, 0));
        println!("--- --- --- --- ---");
        println!("Test name: {}", self.test_name);
        println!("Day 07, part 1: {:?}", res0);
        println!("Day 07, part 2: {:?}", res1);
        (res0, res1)
    }

    fn dfs(&mut self, name: &str) {
        for idx in 0..self.its[name].len() {
            match self.its[name][idx].clone() {
                Pos::Exact(p) => {
                    self.pos.insert(name.into(), p);
                }
                Pos::Delta(o, p) => {
                    self.dfs(&o);
                    let po = self.pos[&o];
                    self.pos.insert(name.into(), (po.0 + p.0, po.1 + p.1));
                }
                Pos::Middle(a, b) => {
                    self.dfs(&a);
                    self.dfs(&b);
                    let pa = self.pos[&a];
                    let pb = self.pos[&b];
                    self.pos
                        .insert(name.into(), ((pb.0 + pa.0) / 2, (pb.1 + pa.1) / 2));
                }
                _ => {}
            }
        }
    }

    fn linear(&self, target: &str) -> Option<(isize, isize)> {
        fn id(ids: &mut HashMap<String, usize>, name: &str) -> usize {
            let next = ids.len();
            *ids.entry(name.to_string()).or_insert(next)
        }

        let (mut ids, mut eqs) = (HashMap::new(), Vec::new());
        for (name, its) in &self.its {
            let n = id(&mut ids, name);
            for it in its {
                match it {
                    Pos::Exact((x, y)) => {
                        eqs.push((vec![(n, 1.0)], *x as f64, *y as f64));
                    }
                    Pos::Delta(o, (ox, oy)) => {
                        let o = id(&mut ids, o);
                        eqs.push((vec![(n, 1.0), (o, -1.0)], *ox as f64, *oy as f64));
                    }
                    Pos::Middle(a, b) => {
                        let a = id(&mut ids, a);
                        let b = id(&mut ids, b);
                        eqs.push((vec![(n, 2.0), (a, -1.0), (b, -1.0)], 0.0, 0.0));
                    }
                    _ => {}
                }
            }
        }

        let target = *ids.get(target)?;

        let mut mat = DMatrix::<f64>::zeros(eqs.len(), ids.len());
        let mut bx = DVector::<f64>::zeros(eqs.len());
        let mut by = DVector::<f64>::zeros(eqs.len());

        for (i, (row, x, y)) in eqs.iter().enumerate() {
            for &(j, coeff) in row {
                mat[(i, j)] = coeff;
            }
            bx[i] = *x;
            by[i] = *y;
        }

        let svd = mat.svd(true, true);
        let x = svd.solve(&bx, 1e-9).ok()?;
        let y = svd.solve(&by, 1e-9).ok()?;

        Some((x[target].round() as isize, y[target].round() as isize))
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
                acc.entry(x.0).or_insert_with(Vec::new).push(x.1);
                acc
            });
        Self {
            test_name,
            its,
            pos: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn test_part1_test0() {
        assert_eq!(Solution::new("test0".into()).run().0, (10185, 13797));
    }
}
