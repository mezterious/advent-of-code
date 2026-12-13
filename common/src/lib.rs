use std::fmt::Display;
use std::time::Instant;

pub fn read_input(dir: &str, day: u8) -> std::io::Result<String> {
    std::fs::read_to_string(format!("{dir}/input/day{day:02}.txt"))
}

pub fn run<A: Display, B: Display>(input: &str, part1: fn(&str) -> A, part2: fn(&str) -> B) {
    let start = Instant::now();
    let answer = part1(input);
    println!("Part 1: {answer}  ({:?})", start.elapsed());

    let start = Instant::now();
    let answer = part2(input);
    println!("Part 2: {answer}  ({:?})", start.elapsed());
}

/// Parses the day number out of a binary name like `day07`.
pub fn day_from_bin_name(name: &str) -> u8 {
    name.trim_start_matches("day")
        .parse()
        .unwrap_or_else(|_| panic!("binary `{name}` should be named dayNN"))
}

/// Generates `main` for a day's binary. The day number comes from the
/// binary's file name, so there's nothing to edit when copying a template.
#[macro_export]
macro_rules! main {
    ($part1:expr, $part2:expr) => {
        fn main() -> std::io::Result<()> {
            let day = $crate::day_from_bin_name(env!("CARGO_BIN_NAME"));
            let input = $crate::read_input(env!("CARGO_MANIFEST_DIR"), day)?;
            $crate::run(&input, $part1, $part2);
            Ok(())
        }
    };
}
