use std::{
    ops::{Add, Sub},
    str::FromStr,
    sync::LazyLock,
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
}

const INPUT_TEXT: &str = include_str!("../input.txt");

static PROGRAM: LazyLock<RobotProgram> =
    LazyLock::new(|| RobotProgram::from_str(INPUT_TEXT).unwrap());

/// Execute the solution for part 1
pub fn part_one() {
    println!("Part 1: Distance Starting at Red");
    let mut prgrm = PROGRAM.clone();
    let distance = prgrm.exec();
    println!("Result: {distance}");
}

/// Execute the solution for part 2
pub fn part_two() {}

#[cfg(test)]
mod tests {
    use super::*;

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
}
