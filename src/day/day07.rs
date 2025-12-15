use crate::day::utils;

pub fn run() {
    let input_string = utils::read_input(07);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}

type Matrix = Vec<Vec<char>>;


fn run_part_one(input_string: &str) -> usize {
    process_part_one(input_string).1
}

fn process_part_one(input_string: &str) -> (Matrix, usize) {
    let mut split_count = 0;
    let mut matrix = Matrix::new();

    input_string.lines()
        .for_each(|line| matrix.push(line.chars().into_iter().collect()));

    // process each row and its immediate previous one
    // assume no splitters on last line
    for i in 1..matrix.len() {
        for j in 0..matrix[i].len() {
            match matrix[i - 1][j] {
                'S' | '|' => {
                    match matrix[i][j] {
                        '.' => {
                            matrix[i][j] = '|';
                        },
                        '^' => {
                            // left&right to |
                            // assume index always in range for these substitutions
                            // assume no 2x^ right next to each other
                            split_count += 1;
                            matrix[i][j - 1] = '|';
                            matrix[i][j + 1] = '|';
                        },
                        '|' => { /* no-op, added in previous match branch? */ },
                        x => { panic!("Unexpected character: {}", x); }
                    }
                },
                '.' | '^' => { /* no-op */ }
                x => { panic!("Unexpected character: {}", x); }
            }
        }
    }
    (matrix, split_count)
}

// fn run_part_two_naive_dfs_attempt(input_string: &str) -> usize {
//     let result_one = process_part_one(input_string);
//     let processed_matrix = result_one.0;
//
//     let mut stack: Vec<UVec2> = Vec::new();
//     let start_x_pos = processed_matrix[0].iter().position(|&x| x == 'S').unwrap();
//     stack.push(UVec2::new(start_x_pos as u32, 0u32));
//
//     let mut path_count = 0;
//
//     // DFS
//     while !stack.is_empty() {
//         let observable_pos = stack.pop().unwrap();
//
//         if observable_pos.y as usize >= (processed_matrix.len() - 2) {
//             path_count += 1;
//             continue;
//         }
//
//         let next = processed_matrix[observable_pos.y as usize + 2][observable_pos.x as usize];
//         match next {
//             '|' => {
//                 // bottom one to stack
//                 stack.push(UVec2::new(observable_pos.x, observable_pos.y + 2));
//             },
//             '^' => {
//                 stack.push(UVec2::new(observable_pos.x - 1, observable_pos.y + 2));
//                 stack.push(UVec2::new(observable_pos.x + 1, observable_pos.y + 2));
//             },
//             x => {
//                 panic!("Unexpected character: {}", x);
//             }
//         }
//     }
//
//     path_count
// }

fn run_part_two(input_string: &str) -> usize {
    // pascal triangle style falling approach
    let result_one = process_part_one(input_string);
    let processed_matrix = result_one.0;

    let mut count_matrix: Vec<Vec<usize>> = vec![vec![0; processed_matrix[0].len()]; processed_matrix.len()];

    let start_x_pos = processed_matrix[0].iter().position(|&x| x == 'S').unwrap();
    count_matrix[0][start_x_pos] = 1;

    for y in 0..(processed_matrix.len() - 1) {
        // process each row, sum the blocks above, duplicate + sum if splitter

        for x in 0..processed_matrix[y].len() {
            let operator = processed_matrix[y + 1][x];
            match operator {
                '|' => {
                    count_matrix[y + 1][x] += count_matrix[y][x];
                },
                '^' => {
                    count_matrix[y + 1][x - 1] += count_matrix[y][x];
                    count_matrix[y + 1][x + 1] += count_matrix[y][x];
                },
                '.' => { /* no-op*/}
                x => {
                    panic!("Unexpected character: {}", x);
                }
            }
        }
    }


    count_matrix[count_matrix.len() - 1].iter().sum()
}

#[cfg(test)]
mod tests {
    use crate::day::day07::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 21);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(07)), 1504);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 40);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(07)), 5137133207830);
    }
}
