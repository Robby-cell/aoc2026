use std::ops::Index;

use aoc2026::read_file;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Tile {
    Ground,
    Tree,
}

impl Tile {
    const unsafe fn from_char_unchecked(c: char) -> Self {
        match c {
            '.' => Self::Ground,
            '#' => Self::Tree,
            _ => unreachable!(),
        }
    }

    const fn is_tree(self) -> bool {
        matches!(self, Self::Tree)
    }
}

struct Map {
    data: Box<[Tile]>,
    rows: usize,
    cols: usize,
}

impl Map {
    fn new(s: &str) -> Self {
        let s = s.trim();
        let len = s.len();
        let cols = s.find('\n').expect("must be a new line in file");
        let rows = len / cols;

        assert!(cols * rows == len - rows + 1, "incomplete row");

        let len = rows * cols;
        let mut data = Box::new_uninit_slice(len);
        let mut i = 0;
        for c in s.chars().filter(|c| !c.is_whitespace()) {
            let tile = unsafe { Tile::from_char_unchecked(c) };
            data[i] = std::mem::MaybeUninit::new(tile);
            i += 1;
        }
        assert!(i == len, "not enough elements written");
        let data = unsafe { data.assume_init() };

        Self { data, rows, cols }
    }

    #[allow(unused)]
    fn is_sized_square_at(&self, position: (usize, usize), size: usize) -> bool {
        self[position].is_tree()
            && unsafe { self.is_sized_square_at_assume_top_tree(position, size) }
    }

    unsafe fn is_sized_square_at_assume_top_tree(
        &self,
        position: (usize, usize),
        size: usize,
    ) -> bool {
        self[(position.0 + size, position.1)].is_tree()
            && self[(position.0 + size, position.1 + size)].is_tree()
            && self[(position.0, position.1 + size)].is_tree()
    }

    fn is_sized_square_rotated_at(&self, (i, j): (usize, usize), size: usize, rot: usize) -> bool {
        self[(i + rot, j)].is_tree()
            && self[(i + size, j + rot)].is_tree()
            && self[(i + size - rot, j + size)].is_tree()
            && self[(i, j + size - rot)].is_tree()
    }

    fn count_squares_at<const ROTATE: bool>(&self, (i, j): (usize, usize)) -> u32 {
        let mut count = 0;
        for size in 1..=((self.cols - i).min(self.rows - j) - 1) {
            let rotate = if ROTATE { size } else { 1 };

            if !ROTATE {
                if self.is_sized_square_at((i, j), size) {
                    count += 1;
                }
            } else {
                for r in 0..rotate {
                    if self.is_sized_square_rotated_at((i, j), size, r) {
                        count += 1;
                    }
                }
            }
        }
        count
    }
}

impl Index<(usize, usize)> for Map {
    type Output = Tile;
    fn index(&self, index: (usize, usize)) -> &Self::Output {
        &self.data[index.0 * self.cols + index.1]
    }
}

fn main() {
    let contents = read_file!();
    let map = Map::new(&contents);

    let mut count = 0;
    for i in 0..map.rows {
        for j in 0..map.cols {
            let pos = (i, j);
            count += map.count_squares_at::<false>(pos);
        }
    }

    println!("part 1: {count}");

    let mut count = 0;
    for i in 0..map.rows {
        for j in 0..map.cols {
            let pos = (i, j);
            count += map.count_squares_at::<true>(pos);
        }
    }

    println!("part 2: {count}");
}
