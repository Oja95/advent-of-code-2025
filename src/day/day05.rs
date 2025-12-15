use crate::day::utils;
use std::cmp::max;

pub fn run() {
    let input_string = utils::read_input(05);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}

fn parse_input(input_string: &str) -> (Vec<(usize, usize)>, Vec<usize>) {

    let mut ranges = Vec::new();
    let mut ingredients = Vec::new();

    let mut parsing_ranges = true;
    input_string.lines()
        .for_each(|line| {
            if line.is_empty() {
                parsing_ranges = false;
                return;
            }

            if parsing_ranges {
                let mut split = line.split("-");
                let min = split.next().unwrap().parse::<usize>().unwrap();
                let max = split.next().unwrap().parse::<usize>().unwrap();
                ranges.push((min, max));
            } else {
                ingredients.push(line.parse::<usize>().unwrap())
            }
        });

    (ranges, ingredients)
}

fn run_part_one(input_string: &str) -> usize {
    let input = parse_input(input_string);
    let mut fresh_ingredients = 0;
    for ingredient_id in input.1 {
        for range in &input.0 {
            if ingredient_id >= range.0 && ingredient_id <= range.1 {
                fresh_ingredients += 1;
                break;
            }
        }
    }

    fresh_ingredients
}


fn run_part_two(input_string: &str) -> usize {
    let input = parse_input(input_string);
    let mut elements_in_ranges = 0;

    let mut ranges = input.0;

    ranges.sort_by(|a, b| a.0.cmp(&b.0));
    let mut current_range = ranges[0];

    for i in 1..ranges.len() {

        let observable_range = ranges[i];
        if current_range.1 + 1 >= observable_range.0 {
            current_range.1 = max(observable_range.1, current_range.1);
        } else {
            elements_in_ranges += current_range.1 - current_range.0 + 1;
            current_range = observable_range;
        }
    }

    elements_in_ranges += current_range.1 - current_range.0 + 1;

    elements_in_ranges
}

#[cfg(test)]
mod tests {
    use crate::day::day05::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
3-5
10-14
16-20
12-18

1
5
8
11
17
32
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 3);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(05)), 712);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 14);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(05)), 332998283036769);
    }
}
