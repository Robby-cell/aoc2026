use std::collections::HashMap;

use aoc2026::read_file;

fn parse_pair(s: &str) -> (f64, f64) {
    let (x, y) = s.split_once(',').expect("expected x,y");
    (x.parse().unwrap(), y.parse().unwrap())
}

// shortcut: uses f64 RREF; upgrade to exact rationals if coordinates/chains cause precision drift
fn solve<'a>(input: &'a str) -> HashMap<&'a str, (f64, f64)> {
    let mut ids: HashMap<&'a str, usize> = HashMap::new();
    let mut id = |name: &'a str| -> usize {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };

    let mut eqs = Vec::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let parts: Vec<_> = line.split_whitespace().collect();
        match parts.as_slice() {
            [name, "is", "at", coords] => {
                let (x, y) = parse_pair(coords);
                eqs.push((vec![(id(name), 1.0)], x, y));
            }
            [name, "is", "between", a, "and", b] => {
                eqs.push((vec![(id(name), 2.0), (id(a), -1.0), (id(b), -1.0)], 0.0, 0.0));
            }
            [name, "is", offset, "from", base] => {
                let (dx, dy) = parse_pair(offset);
                eqs.push((vec![(id(name), 1.0), (id(base), -1.0)], dx, dy));
            }
            _ => panic!("unexpected line: {line}"),
        }
    }

    let n = ids.len();
    let m = eqs.len();
    let mut rows = vec![vec![0.0; n + 2]; m];
    for (row, (terms, rx, ry)) in rows.iter_mut().zip(eqs) {
        for (col, coeff) in terms {
            row[col] += coeff;
        }
        row[n] = rx;
        row[n + 1] = ry;
    }

    let mut pivots = vec![None; n];
    let mut r = 0;
    for col in 0..n {
        let Some((piv, max_val)) = (r..m)
            .map(|i| (i, rows[i][col].abs()))
            .max_by(|a, b| a.1.total_cmp(&b.1))
        else {
            break;
        };
        if max_val < 1e-9 {
            continue;
        }
        rows.swap(r, piv);
        let scale = rows[r][col];
        for v in &mut rows[r][col..] {
            *v /= scale;
        }
        for i in 0..m {
            if i != r && rows[i][col].abs() > 1e-12 {
                let factor = rows[i][col];
                let (pivot_row, target_row) = if i < r {
                    let (head, tail) = rows.split_at_mut(r);
                    (&tail[0], &mut head[i])
                } else {
                    let (head, tail) = rows.split_at_mut(i);
                    (&head[r], &mut tail[0])
                };
                for j in col..n + 2 {
                    target_row[j] -= factor * pivot_row[j];
                }
            }
        }
        pivots[col] = Some(r);
        r += 1;
    }

    let mut solved = HashMap::new();
    for (name, col) in ids {
        if let Some(row_idx) = pivots[col] {
            let row = &rows[row_idx];
            if (0..n).all(|j| j == col || row[j].abs() < 1e-7) {
                solved.insert(name, (row[n], row[n + 1]));
            }
        }
    }
    solved
}

fn to_int((x, y): (f64, f64)) -> (i64, i64) {
    let (rx, ry) = (x.round(), y.round());
    assert!((x - rx).abs() < 1e-6 && (y - ry).abs() < 1e-6, "non-integer coordinate: ({x}, {y})");
    (rx as i64, ry as i64)
}

fn main() {
    let contents = read_file!();
    let solved = solve(&contents);
    let (sx, sy) = to_int(solved["SHOVEL"]);
    println!("part 1: {sx},{sy}");
    let (xx, xy) = to_int(solved["X"]);
    println!("part 2: {xx},{xy}");
}

#[test]
fn example() {
    let input = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
    let solved = solve(input);
    assert_eq!(to_int(solved["SHOVEL"]), (10185, 13797));
    assert_eq!(solved.get("G"), None);
    assert_eq!(solved.get("H"), None);
}

#[test]
fn coupled_system() {
    let input = "\
A is at 0,0
B is between A and C
C is between B and D
D is at 30,60
X is +5,-10 from B
";
    let solved = solve(input);
    assert_eq!(to_int(solved["B"]), (10, 20));
    assert_eq!(to_int(solved["C"]), (20, 40));
    assert_eq!(to_int(solved["X"]), (15, 10));
}
