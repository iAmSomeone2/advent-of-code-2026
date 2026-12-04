use std::collections::HashMap;
use std::ops::{Index, IndexMut, SubAssign};
use std::{
    ops::{Add, Sub},
    str::FromStr,
    sync::LazyLock,
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum Waypoint {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl core::fmt::Display for Waypoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Red => "r",
            Self::Orange => "o",
            Self::Yellow => "y",
            Self::Green => "g",
            Self::Blue => "b",
            Self::Violet => "v",
        };
        write!(f, "{s}")
    }
}

impl TryFrom<char> for Waypoint {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => Err(()),
        }
    }
}

impl Sub for Waypoint {
    type Output = i32;

    fn sub(self, rhs: Self) -> Self::Output {
        (self as i32) - (rhs as i32)
    }
}

impl Sub<Waypoint> for usize {
    type Output = usize;

    fn sub(self, rhs: Waypoint) -> Self::Output {
        self - (rhs as usize)
    }
}

impl Sub<usize> for Waypoint {
    type Output = Waypoint;

    fn sub(self, rhs: usize) -> Self::Output {
        let value = (self as usize + 6 - rhs % 6) % 6;

        match value {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            5 => Self::Violet,
            _ => unreachable!("value out of range"),
        }
    }
}

impl SubAssign<usize> for Waypoint {
    fn sub_assign(&mut self, rhs: usize) {
        *self = *self - rhs;
    }
}

impl Add<Waypoint> for usize {
    type Output = usize;

    fn add(self, rhs: Waypoint) -> Self::Output {
        self + (rhs as usize)
    }
}

impl Waypoint {
    /// Computes the distance between two [Waypoint]s.
    ///
    /// **NOTE:** A full cycle is a distance of 6. Therefore, getting the distance between [Waypoint]s of the same value will
    /// always return 6.
    fn distance(self, other: Self) -> usize {
        const MAX_DISTANCE: usize = 6;

        if self == other {
            MAX_DISTANCE
        } else if other < self {
            (MAX_DISTANCE - self) + other
        } else {
            (other - self) as usize
        }
    }

    /// Computes the next most-distant [Waypoint] in the cycle which is not `self`.
    fn most_distant_other(self) -> Self {
        self - 1
    }

    /// Given a [HashMap] of points, attempts to locate whichever key would produce the next most-distance step from `self`. If
    /// such a key is found
    fn pop_next_most_distant(self, points: &mut HashMap<Self, usize>) -> Option<(Self, usize)> {
        if points.is_empty() {
            None
        } else if points.len() == 1 {
            // goofy workaround for popping the last entry in the map
            points.drain().last()
        } else {
            let mut most_distant = self.most_distant_other();
            loop {
                if let Some(count) = points.remove(&most_distant) {
                    return Some((most_distant, count));
                }
                most_distant = most_distant.most_distant_other();
            }
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct RobotProgram {
    instructions: Vec<Waypoint>,
    index_ptr: usize,
    current_pt: Waypoint,
}

impl FromStr for RobotProgram {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let instructions = s
            .trim()
            .chars()
            .filter_map(|value| Waypoint::try_from(value).ok())
            .collect();
        Ok(Self {
            instructions,
            ..Default::default()
        })
    }
}

#[derive(Debug, Default)]
#[repr(C, align(8))]
pub struct WaypointCounts([u32; 6]);

impl Index<Waypoint> for WaypointCounts {
    type Output = u32;

    fn index(&self, index: Waypoint) -> &Self::Output {
        &self.0[index as usize]
    }
}

impl IndexMut<Waypoint> for WaypointCounts {
    fn index_mut(&mut self, index: Waypoint) -> &mut Self::Output {
        &mut self.0[index as usize]
    }
}

impl WaypointCounts {
    pub fn optimal_distance(&self) -> u32 {
        let mut current_point = Waypoint::Red;
        let mut prev_point: Waypoint = Waypoint::Red;
        let mut total = 0;

        loop {
            let count = self[current_point];
            if count > 0 {
                // Account for the distance only if `current_point` returns a count
                let point_distance = prev_point.distance(current_point) as u32;
                let loop_distance = (count - 1) * 6;

                total += point_distance + loop_distance;
                prev_point = current_point;
            }

            current_point -= 1;
            if current_point == Waypoint::Red {
                return total;
            }
        }
    }
}

pub struct WaypointOptimizer {
    counts: WaypointCounts,
    index: Waypoint,
    first_step: bool,
}

impl Iterator for WaypointOptimizer {
    type Item = (Waypoint, u32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index == Waypoint::Red && !self.first_step {
            None
        } else {
            let index = self.index;
            let value = self.counts[index];

            self.index -= 1;
            self.first_step = false;

            Some((index, value))
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (6, Some(6))
    }
}

impl ExactSizeIterator for WaypointOptimizer {
    fn len(&self) -> usize {
        6
    }
}

impl IntoIterator for WaypointCounts {
    type Item = (Waypoint, u32);
    type IntoIter = WaypointOptimizer;

    fn into_iter(self) -> Self::IntoIter {
        WaypointOptimizer {
            counts: self,
            index: Waypoint::Red,
            first_step: true,
        }
    }
}

impl RobotProgram {
    /// Makes a single move, returning the distance travelled
    fn step(&mut self) -> usize {
        let target = self.instructions[self.index_ptr];
        let distance = self.current_pt.distance(target);

        self.current_pt = target;
        self.index_ptr += 1;

        distance
    }

    /// Executes the loaded program, returning the total distance travelled.
    pub fn exec(&mut self) -> usize {
        let mut total_distance = 0;
        while self.index_ptr < self.instructions.len() {
            total_distance += self.step();
        }

        total_distance
    }

    fn reset(&mut self) {
        self.index_ptr = 0;
        self.current_pt = Waypoint::Red;
    }

    /// Sorts the program's instructions so that the robot travels the furthest possible distance.
    pub fn optimize(&mut self) {
        let mut counts = WaypointCounts::default();
        for point in self.instructions.drain(..) {
            counts[point] += 1;
        }

        self.instructions.extend(
            counts
                .into_iter()
                .flat_map(|(point, count)| std::iter::repeat_n(point, count as usize)),
        );

        self.reset();
    }

    pub fn optimal_distance(&self) -> u32 {
        let mut counts = WaypointCounts::default();
        for point in &self.instructions {
            counts[*point] += 1;
        }

        counts.optimal_distance()
    }
}

pub const INPUT_TEXT: &str = include_str!("../input.txt");

static PROGRAM: LazyLock<RobotProgram> =
    LazyLock::new(|| RobotProgram::from_str(INPUT_TEXT).unwrap());

/// Execute the solution for part 1
pub fn part_one() {
    println!("===== Part 1 =====");
    let mut prgrm = PROGRAM.clone();
    let distance = prgrm.exec();
    println!("Result: {distance}\n");
}

/// Execute the solution for part 2
pub fn part_two() {
    println!("===== Part 2 =====");
    let prgrm = PROGRAM.clone();
    let distance = prgrm.optimal_distance();
    println!("Result: {distance}\n");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    #[test]
    fn test_waypoint_distance() {
        const TEST_CASES: &[((Waypoint, Waypoint), usize)] = &[
            ((Waypoint::Blue, Waypoint::Blue), 6),    // Full cycle
            ((Waypoint::Red, Waypoint::Green), 3),    // no overflow
            ((Waypoint::Green, Waypoint::Orange), 4), // overflow to next cycle
        ];

        for ((start, end), expected) in TEST_CASES {
            let actual = start.distance(*end);
            assert_eq!(actual, *expected);
        }
    }

    const TEST_INPUTS: [(&str, usize); 4] = [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];

    #[test]
    fn test_exec_program() {
        for (program, expected) in TEST_INPUTS {
            let mut program = RobotProgram::from_str(program).unwrap();
            let actual_distance = program.exec();
            assert_eq!(actual_distance, expected);
        }
    }

    #[test]
    fn test_waypoint_sub_usize() {
        struct TestCase {
            desc: &'static str,
            inputs: (Waypoint, usize),
            expected: Waypoint,
        }

        const TEST_CASES: &[TestCase] = &[
            TestCase {
                desc: "Subtract 0",
                inputs: (Waypoint::Blue, 0),
                expected: Waypoint::Blue,
            },
            TestCase {
                desc: "Subtract 1 from Red",
                inputs: (Waypoint::Red, 1),
                expected: Waypoint::Violet,
            },
            TestCase {
                desc: "Subtract with small overflow",
                inputs: (Waypoint::Red, 4),
                expected: Waypoint::Yellow,
            },
            TestCase {
                desc: "Subtract with large overflow",
                inputs: (Waypoint::Red, 13),
                expected: Waypoint::Violet,
            },
        ];

        for case in TEST_CASES {
            let actual = case.inputs.0 - case.inputs.1;
            assert_eq!(
                actual, case.expected,
                "{}: expected: {:#?}\tactual: {:#?}",
                case.desc, case.expected, actual
            );
        }
    }

    /// Best total over every ordering of `points`.
    fn brute_force_best(points: &mut Vec<Waypoint>, k: usize) -> usize {
        if k == points.len() {
            let mut prgrm = RobotProgram {
                instructions: points.clone(),
                ..Default::default()
            };
            return prgrm.exec();
        }
        (k..points.len())
            .map(|i| {
                points.swap(k, i);
                let best = brute_force_best(points, k + 1);
                points.swap(k, i);
                best
            })
            .max()
            .unwrap()
    }

    #[test]
    fn test_optimize_is_optimal() {
        const LETTERS: &[u8] = b"roygbv";

        // Every string over the six waypoints, up to length 5.
        for len in 1..=5u32 {
            for n in 0..6usize.pow(len) {
                let input: String = (0..len)
                    .map(|d| LETTERS[n / 6usize.pow(d) % 6] as char)
                    .collect();

                let mut prgrm = RobotProgram::from_str(&input).unwrap();
                prgrm.optimize();
                let actual = prgrm.exec();

                let expected = brute_force_best(&mut prgrm.instructions.clone(), 0);
                assert_eq!(actual, expected, "input: {input}");
            }
        }
    }

    #[test]
    fn test_optimize_program() {
        struct TestCase {
            input: &'static str,
            expected: &'static str,
            distance: usize,
        }

        const TEST_CASES: &[TestCase] = &[
            TestCase {
                input: "rybryb",
                expected: "rrbbyy",
                distance: 32,
            },
            TestCase {
                input: "vrvbvg",
                expected: "rvvvbg",
                distance: 33,
            },
        ];

        for case in TEST_CASES {
            let mut prgrm = RobotProgram::from_str(case.input).unwrap();
            prgrm.optimize();
            let actual = prgrm
                .instructions
                .iter()
                .fold(String::new(), |mut acc, point| {
                    write!(acc, "{point}").unwrap();
                    acc
                });

            assert_eq!(actual, case.expected);
            let actual_distance = prgrm.exec();
            assert_eq!(actual_distance, case.distance);
        }
    }

    #[test]
    fn test_optimal_distance() {
        struct TestCase {
            input: &'static str,
            distance: u32,
        }

        const TEST_CASES: &[TestCase] = &[
            TestCase {
                input: "rybryb",
                distance: 32,
            },
            TestCase {
                input: "vrvbvg",
                distance: 33,
            },
        ];

        for case in TEST_CASES {
            let prgrm = RobotProgram::from_str(case.input).unwrap();
            let actual_distance = prgrm.optimal_distance();

            assert_eq!(actual_distance, case.distance);
        }
    }
}
