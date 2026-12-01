use std::{collections::HashMap, fs};

pub fn solve() {
    run("test0");
    run("google");
    run("github");
}

fn run(test_name: &str) -> (u32, u32) {
    let mut its = read_data(test_name)
        .iter()
        .fold(HashMap::new(), |mut acc, &x| {
            acc.entry(x).and_modify(|e| *e += 1).or_insert(1usize);
            acc
        })
        .iter()
        .map(|(&k, &v)| (k, v))
        .collect::<Vec<(u32, usize)>>();
    its.sort_by_key(|(_, a)| *a);
    let res0 = its[its.len() - 1].0 * its[its.len() - 2].0 * its[its.len() - 3].0;
    let res1 = its[0].0 * its[1].0 * its[2].0;
    println!("--- --- --- --- ---");
    println!("Test name: {}", test_name);
    println!("Day 01, part 1: {}", res0);
    println!("Day 01, part 2: {}", res1);
    (res0, res1)
}
fn read_data(test_name: &str) -> Vec<u32> {
    fs::read_to_string(format!("../data/day01/{}.txt", test_name))
        .expect("cannot read input data")
        .split("\n")
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<u32>().expect("cannot parse u32"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn test_part1() {
        assert_eq!(run("test0").0, 186_276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(run("test0").1, 193_050);
    }
}
