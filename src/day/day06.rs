use crate::day::utils;
use itertools::Itertools;

pub fn run() {
    let input_string = utils::read_input(06);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}

type Matrix = Vec<Vec<usize>>;

fn parse_input_part_one(input_string: &str) -> (Matrix, Vec<&str>) {
    let mut matrix = Matrix::new();
    let mut operations: Vec<&str> = vec![];

    input_string.lines().for_each(|line| {
        if line.starts_with('*') || line.starts_with('+') {
            let line_vec = line.split_whitespace().collect_vec();
            operations = line_vec;
        } else {
            let line_vec = line
                .split_whitespace()
                .map(|elem| elem.parse().unwrap())
                .collect();
            matrix.push(line_vec);
        }
    });

    (matrix, operations)
}

fn run_part_one(input_string: &str) -> usize {
    let input = parse_input_part_one(input_string);
    let mut total_sum = 0;

    for i in 0..input.1.len() {
        match input.1[i] {
            "*" => {
                total_sum += input
                    .0
                    .iter()
                    .map(|elem| elem[i])
                    .reduce(|accum, elem| accum * elem)
                    .unwrap();
            }
            "+" => {
                total_sum += input.0.iter().map(|elem| elem[i]).sum::<usize>();
            }
            &_ => {
                panic!("Unknown operation: {}", input.1[i]);
            }
        }
    }

    total_sum
}

fn run_part_two(input_string: &str) -> usize {
    let mut total_sum = 0;

    let part_one = parse_input_part_one(input_string);
    // each column find the largest num to determine the amount of whitespace that needs to be included

    let matrix = part_one.0;
    let mut column_lengths = vec![0usize; matrix[0].len()];
    for x in 0..matrix[0].len() {
        for y in 0..matrix.len() {
            if matrix[y][x].to_string().len() > column_lengths[x] {
                column_lengths[x] = matrix[y][x].to_string().len();
            }
        }
    }

    // produce a matrix that includes the correct amount of whitespace
    let mut new_matrix: Vec<Vec<&str>> = Vec::new();
    input_string.lines().for_each(|line| {
        let mut line_strin_vec: Vec<&str> = Vec::new();
        if line.starts_with('*') || line.starts_with('+') {
            return;
        } else {
            // iterate through line with column lengths + 1 space
            let mut current_line_index = 0;
            for i in 0..column_lengths.len() {
                let current_digit_len = column_lengths[i];
                let mut end_index = current_line_index + current_digit_len;
                if i != column_lengths.len() - 1 {
                    // last element doesnt have space at the end, all others do
                    end_index += 1;
                }
                let element_with_whitespace = &line[current_line_index..end_index];

                line_strin_vec.push(element_with_whitespace);
                current_line_index += current_digit_len + 1;
            }
        }
        new_matrix.push(line_strin_vec);
    });

    // go through each columm with new matrix that also has whitespace and map the digits by
    for x in 0..new_matrix[0].len() {
        // each column index produce all the numbers needed and apply operation?
        let num_lens = column_lengths[x];

        let mut current_operation_result:usize = 0;

        for i in (0..num_lens).rev() {
            let mut current_num:usize = 0;
            for y in 0..new_matrix.len() {
                let candidate = new_matrix[y][x].chars().nth(i).unwrap();
                // first rows are most significant bits so must 10^ them?
                if candidate.is_digit(10) {
                    current_num += (candidate.to_digit(10).unwrap() as usize) * 10usize.pow((new_matrix.len() - y - 1) as u32);
                } else {
                    current_num = current_num / 10;
                }
            }

            match part_one.1[x] {
                "*" => {
                    if current_operation_result == 0 {
                        current_operation_result = current_num;
                    } else {
                        current_operation_result = current_operation_result * current_num;
                    }
                }
                "+" => {
                    total_sum += current_num;
                }
                &_ => {
                    panic!("Unknown operation: {}", part_one.1[x]);
                }
            }
        }

        total_sum += current_operation_result;
    }


    total_sum
}

#[cfg(test)]
mod tests {
    use crate::day::day06::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 4277556);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(06)), 6378679666679);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 3263827);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(06)), 11494432585168);
    }
}
