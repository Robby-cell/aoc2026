use std::collections::HashMap;

use aoc2026::read_file;

fn main() {
    let numbers: Vec<i32> = read_file!()
        .split("\n")
        .map(|line| line.parse().unwrap())
        .collect();
    let mut m = HashMap::<i32, i32>::new();
    numbers
        .into_iter()
        .for_each(|n| *m.entry(n).or_default() += 1);
    let mut n: Vec<_> = m.keys().copied().collect();

    #[allow(unused)]
    let part1 = |a: &i32, b: &i32| m.get(a).unwrap().cmp(m.get(b).unwrap()).reverse();
    #[allow(unused)]
    let part2 = |a: &i32, b: &i32| part1(b, a);

    n.sort_by(part2);

    let res = n[0] * n[1] * n[2];
    dbg!(res);
}
