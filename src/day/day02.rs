use crate::day::utils;

pub fn run() {
    let input_string = utils::read_input(02);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}

fn run_part_one(input_string: &str) -> usize {
    let mut sum: usize = 0;
    let vec = get_ranges(input_string);
    for pair in vec {
        for i in pair.0.parse::<usize>().unwrap()..=pair.1.parse().unwrap() {
            if is_matching(i.to_string()) {
                sum += i;
            }
        }
    }
    sum
}

fn run_part_two(input_string: &str) -> usize {
    let mut sum: usize = 0;
    let vec = get_ranges(input_string);
    for pair in vec {
        for i in pair.0.parse::<usize>().unwrap()..=pair.1.parse().unwrap() {
            if is_matching_complex(i.to_string()) {
                sum += i;
            }
        }
    }
    sum
}

fn get_ranges(input_string: &str) -> Vec<(&str, &str)> {
    input_string
        .split(',')
        .filter_map(|range| {
            let mut parts = range.split('-');
            let start = parts.next()?;
            let end = parts.next()?;
            Some((start, end))
        })
        .collect()
}

fn is_matching(input: String) -> bool {
    if input.len() % 2 != 0 {
        return false;
    }

    let x = &input[0..input.len() / 2];
    input.ends_with(x)
}

fn is_matching_complex(input: String) -> bool {
    let input_len = input.len();
    for i in 1..(input_len / 2 + 1) {
        if input_len % i != 0 {
            continue;
        }

        if chunks_equal(&input, &i) {
            return true;
        }
    }

    false
}

fn chunks_equal(input: &String, chunk_size: &usize) -> bool {
    let pattern = &input[0..*chunk_size];
    for j in (0..input.len()).step_by(*chunk_size) {
        if &input[j..j + chunk_size] != pattern {
            return false
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use crate::day::day02::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from("11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124")
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 1227775554);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(02)), 13919717792);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 4174379265);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(02)), 14582313461);
    }
}
