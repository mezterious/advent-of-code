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

            // trees can be rotated so we need to check possible rotations
            for dc in 1..cols as isize {
                for dr in 0..rows as isize {
                    // (row offset, col offset) of the other three corners
                    let corners = [(dr, dc), (dc, -dr), (dr + dc, dc - dr)];

                    let is_square = corners.iter().all(|&(row_off, col_off)| {
                        let (Some(r), Some(c)) = (
                            row.checked_add_signed(row_off),
                            col.checked_add_signed(col_off),
                        ) else {
                            return false; // off the top or left edge
                        };
                        // None if off the bottom/right edge, Some(false) if empty
                        grid.get(r).and_then(|line| line.get(c)) == Some(&true)
                    });

                    if is_square {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

common::main!(part1, part2);

#[cfg(test)]
mod tests {
    use super::*;

    fn check_part1(grids: &[&str], expected: usize) {
        for (i, grid) in grids.iter().enumerate() {
            assert_eq!(part1(grid), expected, "grid {i}:\n{grid}");
        }
    }
    fn check_part2(grids: &[&str], expected: usize) {
        for (i, grid) in grids.iter().enumerate() {
            assert_eq!(part2(grid), expected, "grid {i}:\n{grid}");
        }
    }

    #[test]
    fn part1_one_square() {
        check_part1(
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
        check_part1(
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

    #[test]
    fn part2_one_square() {
        check_part2(
            &[
                "\
#...#
.....
.....
.....
#...#
",
                "\
.#...
....#
.....
#....
...#.
",
                "\
..#..
.....
#...#
.....
..#..
",
                "\
....#..
.......
#......
.......
......#
.......
..#....
",
            ],
            1,
        );
    }

    #[test]
    fn part2_six_squares() {
        check_part2(
            &[
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
                "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
            ],
            6,
        );
    }

    #[test]
    fn part2_five_squares() {
        let grid = "\
#.###
.##.#
##.##
.#.#.
.##.#
";
        assert_eq!(part2(grid), 5);
    }

    #[test]
    fn part2_oneninetysix_squares() {
        let grid = "\
#######
#######
#######
#######
#######
#######
#######
";
        assert_eq!(part2(grid), 196);
    }
}
