use std::collections::HashMap;
use std::iter::repeat_n;

fn part1(input: &str) -> usize {
    let ring_forwards = String::from("roygbv");

    // puzzle always starts at r so we need to skip the first item
    let mut iter = ring_forwards.chars().cycle().skip(1);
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

fn part2(input: &str) -> usize {
    let ring_backwards = String::from("rvbgyo");

    let mut waypoint_counts = HashMap::new();
    for char in input.chars() {
        let count = waypoint_counts.entry(char).or_insert(0);
        *count += 1;
    }

    let mut new_instruction = String::new();
    for char in ring_backwards.chars() {
        if let Some(&count) = waypoint_counts.get(&char) {
            new_instruction.extend(repeat_n(char, count));
        }
    }

    part1(&new_instruction)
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

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
