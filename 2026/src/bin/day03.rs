fn part1(input: &str) -> usize {
    // parse the input into a grid
    let mut grid: Vec<Vec<bool>> = Vec::new();
    for l in input.lines() {
        let mut row = Vec::new();

        for c in l.chars() {
            row.push(c == '#');
        }

        grid.push(row);
    }

    // visit each cell, skipping cells without a tree
    let rows = grid.len();
    let cols = grid[0].len();

    let mut count = 0;
    for row in 0..rows {
        for col in 0..cols {
            if !grid[row][col] {
                continue;
            }

            // we are in a cell with a tree, so check the
            // surrounding corners for a tree and increment the
            // count if there is one in all corners
            for k in 1..(cols - col).min(rows - row) {
                if grid[row][col + k] && grid[row + k][col] && grid[row + k][col + k] {
                    count += 1;
                }
            }
        }
    }

    count
}

fn part2(input: &str) -> usize {
    todo!()
}

common::main!(part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    fn check(grids: &[&str], expected: usize) {
        for (i, grid) in grids.iter().enumerate() {
            assert_eq!(part1(grid), expected, "grid {i}:\n{grid}");
        }
    }

    #[test]
    fn part1_one_square() {
        check(
            &[
                "\
#...#
.....
.....
.....
#...#
",
                "\
.#..#
.....
.....
.#..#
.....
",
                "\
.....
.....
.##..
.##..
.....
",
                "\
#.###
.##.#
##.##
.#.#.
.##.#
",
            ],
            1,
        );
    }

    #[test]
    fn part1_two_squares() {
        check(
            &[
                "\
#..#
.##.
.##.
#..#
",
                "\
#...#
.....
..#.#
.....
#.#.#
",
                "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
                "\
.##..
.##.#
.....
#.##.
..##.
",
            ],
            2,
        );
    }

    #[test]
    fn part1_five_squares() {
        let grid = "\
#.#.#
.....
#.#.#
.....
#.#.#
";
        assert_eq!(part1(grid), 5);
    }

    #[test]
    fn part1_thirty_squares() {
        let grid = "\
#####
#####
#####
#####
#####
";
        assert_eq!(part1(grid), 30);
    }
}
