use std::str::FromStr;

#[macro_export]
macro_rules! read_file {
    () => {{
        let mut it = std::env::args();
        let path = it.nth(1);
        let path = path.unwrap_or_else(|| format!("{}/input", env!("CARGO_BIN_NAME")));

        std::fs::read_to_string(&path).expect(&format!("failed to read: {path}"))
    }};
}

pub struct Parser<'a> {
    buffer: &'a str,
    offset: usize,
}

impl<'a> Parser<'a> {
    pub const fn new(buffer: &'a str) -> Self {
        Self { buffer, offset: 0 }
    }

    pub fn buffer(&'a self) -> &'a str {
        &self.buffer[self.offset..]
    }
}

impl Parser<'_> {
    pub fn is_next(&self, expected: &str) -> bool {
        self.buffer().starts_with(expected)
    }

    pub fn try_consume_str(&mut self, expected: &str) -> bool {
        if self.is_next(expected) {
            self.offset += expected.len();
            true
        } else {
            false
        }
    }

    pub fn consume_str(&mut self, expected: &str) {
        if !self.try_consume_str(expected) {
            panic!("expected: {expected}");
        }
    }

    pub fn try_parse_number<T: FromStr>(&mut self) -> Option<T> {
        let dist = self
            .buffer()
            .find(|c: char| !c.is_numeric())
            .unwrap_or(self.buffer().len());
        match dist {
            0 => None,
            pos => {
                let value = unsafe { T::from_str(&self.buffer()[0..pos]).unwrap_unchecked() };
                self.offset += pos;
                Some(value)
            }
        }
    }

    pub fn try_consume(&mut self) -> Option<&str> {
        let pos = self
            .buffer()
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(self.buffer().len());
        match pos {
            0 => None,
            pos => {
                let offset = &mut self.offset as *mut usize;
                let buf = &self.buffer()[..pos];
                unsafe {
                    *offset += pos;
                }
                Some(buf)
            }
        }
    }

    pub fn trim_whitespace(&mut self) {
        let pos = self
            .buffer()
            .find(|c: char| !c.is_whitespace())
            .unwrap_or(self.buffer().len());

        self.offset += pos;
    }
}
