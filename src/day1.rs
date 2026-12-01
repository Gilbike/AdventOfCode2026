use std::collections::HashMap;

use crate::DaySolution;

pub(crate) struct DayOne {
    ordered: Vec<[i32; 2]>,
}

impl DaySolution for DayOne {
    fn new(lines: Vec<String>) -> Self {
        let mut occurences = HashMap::<i32, i32>::new();

        lines
            .iter()
            .map(|line| line.parse::<i32>().unwrap())
            .for_each(|number| {
                if let Some(occurence) = occurences.get_mut(&number) {
                    *occurence += 1;
                } else {
                    occurences.insert(number, 1);
                }
            });

        let mut flattened: Vec<[i32; 2]> =
            occurences.iter().map(|item| [*item.0, *item.1]).collect();
        flattened.sort_unstable_by(|x, y| y[1].cmp(&x[1]));

        Self { ordered: flattened }
    }

    fn part_one(&mut self) -> i32 {
        self.ordered.iter().take(3).map(|item| item[0]).product()
    }

    fn part_two(&mut self) -> i32 {
        self.ordered
            .iter()
            .rev()
            .take(3)
            .map(|item| item[0])
            .product()
    }
}
