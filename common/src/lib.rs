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
