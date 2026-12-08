use std::str::FromStr;

use aoc2026::{Parser, read_file};

#[derive(Debug)]
struct Info<'a> {
    seed: &'a str,
    password_start: usize,
    password_length: usize,
}

#[derive(Debug)]
struct MalformedInfo;

impl<'a> FromStr for Info<'a> {
    type Err = MalformedInfo;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut p = Parser::new(s);

        p.consume_str("Seed: ");
        // SAFETY:
        // This will be used correctly. Buffer itself will not be modified,
        // the memory will live long enough.
        let seed = unsafe { std::mem::transmute(p.try_consume().unwrap()) };

        p.trim_whitespace();
        p.consume_str("Password start: ");

        let password_start: usize = p.try_parse_number().unwrap();

        p.trim_whitespace();
        p.consume_str("Password length: ");

        let password_length: usize = p.try_parse_number().unwrap();

        Ok(Self {
            seed,
            password_start,
            password_length,
        })
    }
}

fn part1(info: &Info<'_>) -> String {
    let mut s = String::with_capacity(2048);
    s.push_str(info.seed);

    let required = info.password_start + info.password_length;

    let mut i = 0;
    while s.len() < required {
        let base = i;
        for i in 0..(base + 1) {
            s.push(s.chars().nth(base + base - i).unwrap());
        }
        i += 1;
    }
    s
}

fn char_at(seed: &[char], mut idx: u128) -> char {
    let len = seed.len() as u128;
    while idx >= len {
        let d = idx - len;
        let b = ((8 * d + 1).isqrt() - 1) / 2;
        let k = d - b * (b + 1) / 2;
        idx = 2 * b - k;
    }
    seed[idx as usize]
}

fn password_at(seed: &str, start: u128, length: usize) -> String {
    let seed: Vec<char> = seed.chars().collect();
    (0..length as u128)
        .map(|offset| char_at(&seed, start - 1 + offset))
        .collect()
}

fn part2(info: &Info<'_>) -> String {
    const OFFSET: u128 = 100_000_000_000_000;
    password_at(
        info.seed,
        info.password_start as u128 + OFFSET,
        info.password_length,
    )
}

fn main() {
    let content = read_file!();

    let info = Info::from_str(&content).unwrap();

    // let info = Info {
    //     seed: "abcde",
    //     password_start: 60,
    //     password_length: 8,
    // };
    let s = part1(&info);
    println!(
        "part 1: {}",
        &s[info.password_start - 1..info.password_start + info.password_length - 1]
    );
    println!("part 2: {}", part2(&info));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_part1_simulation() {
        for seed in ["ab", "abcde", "abcdefghij"] {
            let info = Info {
                seed,
                password_start: 2000,
                password_length: 50,
            };
            let simulated = part1(&info);
            let direct = password_at(seed, 1, simulated.len());
            assert_eq!(simulated, direct);
        }
    }
}
