use std::collections::HashMap;

fn part1(input: &str) -> u32 {
    let mut id_counts = HashMap::new();
    for line in input.lines() {
        let id: u32 = line.parse().unwrap();
        let count = id_counts.entry(id).or_insert(0);
        *count += 1;
    }

    let mut id_counts_sorted: Vec<(u32, u8)> = id_counts.into_iter().collect();
    id_counts_sorted.sort_by(|a, b| b.1.cmp(&a.1));

    let most_common = &id_counts_sorted[0..3];
    most_common.iter().map(|(id, _)| id).product()
}

fn part2(input: &str) -> u32 {
    let mut id_counts = HashMap::new();
    for line in input.lines() {
        let id: u32 = line.parse().unwrap();
        let count = id_counts.entry(id).or_insert(0);
        *count += 1;
    }

    let mut id_counts_sorted: Vec<(u32, u8)> = id_counts.into_iter().collect();
    id_counts_sorted.sort_by(|a, b| b.1.cmp(&a.1));

    // dodgy but using because I know the vector has more than 3 items
    let least_common = &id_counts_sorted[id_counts_sorted.len() - 3..];
    least_common.iter().map(|(id, _)| id).product()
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
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
