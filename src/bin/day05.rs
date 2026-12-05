use std::{collections::HashSet, str::FromStr};

use aoc2026::read_file;

struct State {
    value: u64,
}

/// The number is 0-9. Not a char code.
#[derive(Debug, Clone)]
enum Cmd {
    Append(u8),

    Mul(u8),

    Div(u8),

    Replace { from: u8, to: u8 },

    Oct,

    Bksp,
}

struct Parser<'a> {
    data: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    const fn new(data: &'a str) -> Self {
        Self { data, pos: 0 }
    }
}

impl Parser<'_> {
    fn consume(&mut self, s: &str) -> bool {
        if self.data[self.pos..].starts_with(s) {
            self.pos += s.len();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, s: &str) {
        if !self.consume(s) {
            panic!("expected to find '{s}' but didn't");
        }
    }

    fn try_consume_number(&mut self) -> Option<u64> {
        let buf = &self.data[self.pos..];
        let p = buf
            .chars()
            .position(|c| !c.is_numeric())
            .expect("should be at least one valid non numeric char remaining");
        let v = buf[..p].parse().ok()?;
        self.pos += p;
        Some(v)
    }
}

impl FromStr for Cmd {
    type Err = !;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parser = Parser::new(s);
        parser.expect("[");

        if parser.consume("bksp") {
            parser.expect("]");
            return Ok(Cmd::Bksp);
        }
        if parser.consume("oct") {
            parser.expect("]");
            return Ok(Cmd::Oct);
        }

        if parser.consume("*") {
            let n = parser.try_consume_number().unwrap();
            parser.expect("]");
            return Ok(Cmd::Mul(n as u8));
        }
        if parser.consume("/") {
            let n = parser.try_consume_number().unwrap();
            parser.expect("]");
            return Ok(Cmd::Div(n as u8));
        }

        let n = parser.try_consume_number().unwrap();
        if parser.consume("->") {
            let n2 = parser.try_consume_number().unwrap();
            parser.expect("]");
            Ok(Cmd::Replace {
                from: n as u8,
                to: n2 as u8,
            })
        } else {
            parser.expect("]");
            Ok(Cmd::Append(n as u8))
        }
    }
}

impl State {
    fn new(value: u64) -> Self {
        Self { value }
    }

    fn execute(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Append(v) => {
                self.value *= 10;
                self.value += v as u64;
            }
            Cmd::Mul(v) => self.value *= v as u64,
            Cmd::Div(v) => self.value /= v as u64,
            Cmd::Replace { from, to } => {
                use std::io::{Cursor, Write};

                let mut buf = [0u8; 24];
                let mut cursor = Cursor::new(&mut buf[..]);
                write!(&mut cursor, "{}", self.value).expect("failed to write");

                let len = cursor.position();
                let buf = &mut buf[..len as usize];

                buf.iter_mut().for_each(|c| {
                    if *c == from + b'0' {
                        *c = to + b'0';
                    }
                });

                let value = unsafe {
                    std::str::from_utf8_unchecked(buf)
                        .parse()
                        .expect("should be valid number")
                };
                self.value = value;
            }
            Cmd::Oct => {
                use std::io::{Cursor, Write};

                let mut buf = [0u8; 32];
                let mut cursor = Cursor::new(&mut buf[..]);
                write!(&mut cursor, "{:o}", self.value).expect("failed to write");

                let len = cursor.position();
                let buf = &buf[..len as usize];

                let value = unsafe {
                    std::str::from_utf8_unchecked(buf)
                        .parse()
                        .expect("should be valid number")
                };
                self.value = value;
            }
            Cmd::Bksp => self.value /= 10,
        }
    }

    const fn value(&self) -> u64 {
        self.value
    }
}

fn generate_sequences(cmds: &[Cmd], max_len: usize) -> Vec<Vec<Cmd>> {
    fn generate(cmds: &[Cmd], current: &mut Vec<Cmd>, max_len: usize, result: &mut Vec<Vec<Cmd>>) {
        if !current.is_empty() {
            result.push(current.clone());
        }

        if current.len() == max_len {
            return;
        }

        for cmd in cmds {
            current.push(cmd.clone());
            generate(cmds, current, max_len, result);
            current.pop();
        }
    }

    let mut result = Vec::new();
    generate(cmds, &mut Vec::new(), max_len, &mut result);
    result
}

fn part2(cmds: &[Cmd]) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut stack = vec![0];
    while let Some(v) = stack.pop() {
        for cmd in cmds {
            let mut state = State::new(v);
            state.execute(cmd.clone());
            // Exceeding 4 digits (> 9999) is a no-op back to `v`, which is already in `seen`.
            if state.value() <= 9999 && seen.insert(state.value()) {
                stack.push(state.value());
            }
        }
    }
    seen.iter().sum()
}

fn main() {
    let contents = read_file!();

    let cmds: Vec<_> = contents
        .lines()
        .flat_map(|line| line.split(" ").map(|chunk| Cmd::from_str(chunk).unwrap()))
        .collect();

    let sequences = generate_sequences(&cmds, 3);

    let mut set = HashSet::new();
    for seq in sequences {
        let mut state = State::new(0);
        for cmd in seq {
            state.execute(cmd);
        }
        set.insert(state.value());
    }

    println!("part 1: {}", set.iter().sum::<u64>());
    println!("part 2: {}", part2(&cmds));
}

#[test]
fn run_tests() {
    let cmds: Vec<_> = "[9] [*9] [/2] [1->9] [oct] [bksp]"
        .split(' ')
        .map(|s| Cmd::from_str(s).unwrap())
        .collect();
    assert_eq!(part2(&cmds), 35_332_647);
}
