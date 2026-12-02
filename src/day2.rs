use crate::DaySolution;

#[derive(Copy, Clone)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn offset(&self) -> i32 {
        *self as i32
    }

    fn from_char(c: char) -> Self {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => Self::Red,
        }
    }
}

pub struct DayTwo {
    input: Vec<char>,
}

impl DaySolution for DayTwo {
    fn new(mut lines: Vec<String>) -> Self {
        let mut chars: Vec<char> = lines.remove(0).chars().collect();
        chars.insert(0, 'r');

        Self { input: chars }
    }

    fn part_one(&mut self) -> i32 {
        let mut distance = 0;

        self.input.iter().as_slice().windows(2).for_each(|values| {
            let current = Waypoint::from_char(values[0]).offset();
            let next = Waypoint::from_char(values[1]).offset();

            let to_take = if next - current > 0 {
                next - current
            } else {
                6 + (next - current)
            };

            distance += to_take
        });

        return distance;
    }

    fn part_two(&mut self) -> i32 {
        let mut usables: [i32; 6] = [0; 6];

        for c in self.input.iter() {
            let index: usize = if *c == 'r' {
                0
            } else {
                (6 - Waypoint::from_char(*c).offset()) as usize
            };

            usables[index] += 1;
        }

        let mut diff = 0;
        let mut sum = 0;
        for count in usables.iter() {
            if *count == 0 {
                diff += 1;
                continue;
            }

            if diff != 0 {
                sum += 6 - diff;
                diff = 0;
            }

            if count - 1 > 0 {
                sum += (count - 1) * 6;
            }

            diff += 1;
        }

        sum
    }
}
