use std::collections::HashMap;

use aoc2026::read_file;

fn main() {
    let contents = read_file!();

    let cmds = ['r', 'o', 'y', 'g', 'b', 'v'];
    let m = {
        let mut m = HashMap::new();
        for (i, c) in cmds.iter().enumerate() {
            let mut im = HashMap::new();
            for off in 0..cmds.len() {
                im.insert(cmds[(i + off) % cmds.len()], ((off + 5) % 6) + 1);
            }
            m.insert(*c, im);
        }
        m
    };

    let mut total = 0;
    let mut cur = 'r';

    // for part 2:
    let mut counts = HashMap::new();
    for cmd in cmds {
        counts.insert(cmd, 0);
    }

    for c in contents.chars() {
        let step = m.get(&cur).and_then(|m| m.get(&c));
        step.into_iter().for_each(|&v| {
            total += v;
        });
        cur = c;

        // part 2:
        counts.get_mut(&c).into_iter().for_each(|n| *n += 1);
    }

    println!("part 1: {total}");

    println!("part 2: {}", {
        (counts.get(&'r').unwrap() * 6)
            // we will have at least one of everything, so we dont have to do any logic to account for this
            +((counts.get(&'v').unwrap() * 6) - 1)
            +((counts.get(&'b').unwrap() * 6) - 1)
            +((counts.get(&'g').unwrap() * 6) - 1)
            +((counts.get(&'y').unwrap() * 6) - 1)
            +((counts.get(&'o').unwrap() * 6) - 1)
    });
}
