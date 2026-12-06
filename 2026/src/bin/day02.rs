fn part1(input: &str) -> usize {
    let pattern = String::from("roygbv");

    let mut iter = pattern.chars().cycle().skip(1);
    let mut total_distance = 0;

    for target in input.trim().chars() {
        loop {
            let current = iter.next().unwrap();
            total_distance += 1;
            if current == target {
                break;
            }
        }
    }

    total_distance
}

fn part2(input: &str) -> u32 {
    todo!()
}

fn main() -> std::io::Result<()> {
    let input = common::read_input(env!("CARGO_MANIFEST_DIR"), 2)?;
    common::run(&input, part1, part2);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    // #[test]
    /*fn part2_example() {
        assert_eq!(part2(EXAMPLE), 0);
    }*/
}
