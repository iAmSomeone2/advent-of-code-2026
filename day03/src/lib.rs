pub fn part_one() {}
pub fn part_two() {}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestCase {
        input: &'static str,
        expected: usize,
        description: &'static str,
    }

    const PART_ONE_CASES: &[TestCase] = &[
        TestCase {
            input: r#"#...#
.....
.....
.....
#...#"#,
            expected: 1,
            description: "one square #1",
        },
        TestCase {
            input: r#".#..#
.....
.....
.#..#
....."#,
            expected: 1,
            description: "one square #2",
        },
        TestCase {
            input: r#".....
.....
.##..
.##..
....."#,
            expected: 1,
            description: "one square #3",
        },
        TestCase {
            input: r#"#.###
.##.#
##.##
.#.#.
.##.#"#,
            expected: 1,
            description: "one square #4",
        },
        TestCase {
            input: r#"#..#
.##.
.##.
#..#"#,
            expected: 2,
            description: "two squares #1",
        },
        TestCase {
            input: r#"#...#
.....
..#.#
.....
#.#.#"#,
            expected: 2,
            description: "two squares #2",
        },
        TestCase {
            input: r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"#,
            expected: 2,
            description: "two squares #3",
        },
        TestCase {
            input: r#".##..
.##.#
.....
#.##.
..##."#,
            expected: 2,
            description: "two squares #4",
        },
        TestCase {
            input: r#"#.#.#
.....
#.#.#
.....
#.#.#"#,
            expected: 5,
            description: "5 squares",
        },
        TestCase {
            input: r#"#####
#####
#####
#####
#####"#,
            expected: 30,
            description: "30 squares",
        },
    ];
}
