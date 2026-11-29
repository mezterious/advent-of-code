fn part1(input: &str) -> u64 {
    todo!()
}

fn part2(input: &str) -> u64 {
    todo!()
}

fn main() -> std::io::Result<()> {
    let input = common::read_input(env!("CARGO_MANIFEST_DIR"), 1)?;
    common::run(&input, part1, part2);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
paste the puzzle's example here
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }
}
