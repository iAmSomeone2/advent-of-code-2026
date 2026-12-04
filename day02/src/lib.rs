use std::collections::HashMap;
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

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => unreachable!("Something is wrong with the input data!"),
        }
    }
}

impl TryFrom<i32> for Waypoint {
    type Error = &'static str;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Red),
            1 => Ok(Self::Orange),
            2 => Ok(Self::Yellow),
            3 => Ok(Self::Green),
            4 => Ok(Self::Blue),
            5 => Ok(Self::Violet),
            _ => Err("value out of range"),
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
        let (value, did_wrap) = (self as usize).overflowing_sub(rhs);
        let value = if did_wrap {
            let overflow = usize::MAX - value;
            5 - (overflow % 6)
        } else {
            value
        };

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

impl Add<Waypoint> for usize {
    type Output = usize;

    fn add(self, rhs: Waypoint) -> Self::Output {
        self + (rhs as usize)
    }
}

impl Waypoint {
    fn distance(&self, other: Self) -> usize {
        const MAX_DISTANCE: usize = 6;

        if *self == other {
            MAX_DISTANCE
        } else if other < *self {
            (MAX_DISTANCE - *self) + other
        } else {
            (other - *self) as usize
        }
    }

    fn most_distant(&self) -> Self {
        *self - 1
    }

    fn pop_next_most_distant(&self, points: &mut HashMap<Self, usize>) -> Option<(Self, usize)> {
        if points.is_empty() {
            return None;
        }

        let mut most_distant = self.most_distant();
        for _ in 0..5 {
            if let Some(count) = points.remove(&most_distant) {
                return Some((most_distant, count));
            }
            most_distant = most_distant.most_distant();
        }
        None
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
        let instructions = s.trim().chars().map(Waypoint::from).collect();
        Ok(Self {
            instructions,
            ..Default::default()
        })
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
    fn exec(&mut self) -> usize {
        let mut total_distance = 0;
        while self.index_ptr < self.instructions.len() {
            total_distance += self.step();
        }

        total_distance
    }

    /// Sorts the program's instructions so that the robot travels the furthest possible distance.
    fn optimize(&mut self) {
        let mut points: HashMap<Waypoint, usize> =
            self.instructions
                .iter()
                .fold(HashMap::new(), |mut acc, waypoint| {
                    let count = acc.entry(*waypoint).or_default();
                    *count += 1;
                    acc
                });

        let mut current_point = Some(Waypoint::Red);
        self.instructions.clear();

        // Dump all of our Reds first
        if let Some((point, count)) = points.remove_entry(&Waypoint::Red) {
            for _ in 0..count {
                self.instructions.push(point);
            }
        }

        while let Some(current_pt) = current_point
            && !points.is_empty()
        {
            if let Some((point, count)) = current_pt.pop_next_most_distant(&mut points) {
                for _ in 0..count {
                    self.instructions.push(point);
                }
                current_point = Some(point);
            } else {
                current_point = None;
            }
        }
    }
}

const INPUT_TEXT: &str = include_str!("../input.txt");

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
    let mut prgrm = PROGRAM.clone();
    prgrm.optimize();
    let distance = prgrm.exec();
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

    const TEST_INPUTS: [(&'static str, usize); 4] = [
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
}
