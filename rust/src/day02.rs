use std::{collections::HashMap, fs};

pub fn solve() {
    run("test0");
    run("google");
    run("github");
}

fn run(test_name: &str) -> (usize, usize) {
    let code = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let sort = HashMap::from([('r', 0), ('v', 1), ('b', 2), ('g', 3), ('y', 4), ('o', 5)]);
    let mut its = read_data(test_name);
    let res0 = calc(&its, &code);
    its.sort_by(|a, b| sort[a].cmp(&sort[b]));
    let res1 = calc(&its, &code);
    println!("--- --- --- --- ---");
    println!("Test name: {}", test_name);
    println!("Day 02, part 1: {}", res0);
    println!("Day 02, part 2: {}", res1);
    (res0, res1)
}

fn calc(its: &[char], code: &HashMap<char, usize>) -> usize {
    let (mut pos, mut mov) = (0usize, 0usize);
    for it in its.iter() {
        if code[it] > pos {
            mov += code[it] - pos;
        } else if code[it] < pos {
            mov += (code[it] + code.len() - pos) % code.len();
        } else {
            mov += code.len();
        }
        pos = code[it];
    }
    mov
}

fn read_data(test_name: &str) -> Vec<char> {
    fs::read_to_string(format!("../data/day02/{}.txt", test_name))
        .expect("cannot read input data")
        .split("")
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<char>().expect("cannot parse char"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn test_part1_case0() {
        assert_eq!(run("test0").0, 16);
    }

    #[test]
    fn test_part1_case1() {
        assert_eq!(run("test1").0, 11);
    }

    #[test]
    fn test_part1_case2() {
        assert_eq!(run("test2").0, 30);
    }

    #[test]
    fn test_part1_case3() {
        assert_eq!(run("test3").0, 35);
    }

    #[test]
    fn test_part2_case0() {
        assert_eq!(run("test4").1, 32);
    }

    #[test]
    fn test_part2_case1() {
        assert_eq!(run("test5").1, 33);
    }
}
