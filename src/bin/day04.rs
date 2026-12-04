use aoc2026::read_file;

fn count_for(s: &str) -> usize {
    let b = s.as_bytes();
    (1..=b.len())
        .find(|&len| {
            (0..len).all(|i| {
                let mut known = b[i..].iter().step_by(len).filter(|&&c| c != b'?');
                let first = known.next();
                known.all(|c| Some(c) == first)
            })
        })
        .expect("empty barcode")
}

fn main() {
    let contents = read_file!();
    let total: usize = contents
        .lines()
        .filter(|l| !l.is_empty())
        .map(count_for)
        .sum();
    println!("part 1: {total}");

    let total: usize = count_for(&contents.lines().collect::<String>());
    println!("part 2: {total}");
}

#[test]
fn run_tests() {
    let example = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];
    for (s, expected) in example {
        assert_eq!(count_for(s), expected, "{s}");
    }
    assert_eq!(example.iter().map(|(s, _)| count_for(s)).sum::<usize>(), 16);
    assert_eq!(count_for("??r?o?"), 3);
}
