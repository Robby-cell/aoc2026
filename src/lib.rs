#[macro_export]
macro_rules! read_file {
    () => {{
        let mut it = std::env::args();
        _ = it.next();
        let path = it.next();
        let path = path.unwrap_or_else(|| format!("{}/input", env!("CARGO_BIN_NAME")));

        std::fs::read_to_string(&path).expect(&format!("failed to read: {path}"))
    }};
}
