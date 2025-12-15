use crate::day::utils;
use std::cmp::max;
use std::collections::HashMap;

pub fn run() {
    let input_string = utils::read_input(03);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}

fn run_part_one(input_string: &str) -> usize {
    let mut sum: usize = 0;
    let digits_lists = extract_digit_lists(input_string);

    for digit_list in digits_lists {
        sum += largest_by_n(&*digit_list, 2, &mut HashMap::new())
    }

    sum
}

fn run_part_two(input_string: &str) -> usize {
    let mut sum: usize = 0;
    let digits_lists: Vec<Vec<usize>> = extract_digit_lists(input_string);

    for digit_list in digits_lists {
        sum += largest_by_n(&*digit_list, 12, &mut HashMap::new());
    }

    sum
}

fn extract_digit_lists(input_string: &str) -> Vec<Vec<usize>> {
    let digits_lists: Vec<Vec<usize>> = input_string.lines()
        .map(|line| line.chars()
            .map(|c| c.to_digit(10).unwrap() as usize)
            .collect())
        .collect();
    digits_lists
}

fn largest_by_n<'a>(input_array: &'a [usize], n: usize, dp: &mut HashMap<(&'a [usize], usize), usize>) -> usize {
    if let Some(value) = dp.get(&(input_array, n)) {
        return *value;
    }

    if n == 0 {
        return 0;
    }

    if input_array.len() == 1 && n == 1 {
        return input_array[0];
    }

    if input_array.len() < n || input_array.is_empty() {
        return 0;
    }

    let sub_array = &input_array[1..];
    let sub_sum_with = input_array[0] * 10_usize.pow((n - 1) as u32) + largest_by_n(sub_array, n - 1, dp);
    let sub_sum_without = largest_by_n(sub_array, n, dp);

    let res = max(sub_sum_with, sub_sum_without);
    dp.insert((input_array, n), res);
    res
}

#[cfg(test)]
mod tests {
    use crate::day::day03::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
987654321111111
811111111111119
234234234234278
818181911112111
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 357);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(03)), 17087);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 3121910778619);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(03)), 169019504359949);
    }
}
