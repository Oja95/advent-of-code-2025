use crate::day::utils;
use glam::IVec2;

pub fn run() {
    let input_string = utils::read_input(04);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}

type Matrix = Vec<Vec<char>>;

static ADJACENT_DELTAS: [IVec2; 8] = [
    IVec2::new(0, 1),
    IVec2::new(1, 0),
    IVec2::new(0, -1),
    IVec2::new(-1, 0),
    IVec2::new(1, 1),
    IVec2::new(-1, 1),
    IVec2::new(1, -1),
    IVec2::new(-1, -1),
];

fn input_into_matrix(input_string: &str) -> Vec<Vec<char>> {
    let mut matrix = Matrix::new();

    input_string.lines()
        .for_each(|line| matrix.push(line.chars().into_iter().collect()));
    matrix
}

fn run_part_one(input_string: &str) -> usize {
    let matrix = input_into_matrix(input_string);
    get_removable_rolls_positions(&matrix).len()
}

fn get_removable_rolls_positions(matrix: &Vec<Vec<char>>) -> Vec<IVec2> {
    let mut removable_rolls: Vec<IVec2> = Vec::new();

    for y in 0..matrix.len() {
        for x in 0..matrix[y].len() {
            let current_char = matrix[y][x];
            if current_char != '@' {
                continue;
            }

            let mut adjacent_rolls_count = 0;
            let pos = IVec2::new(x as i32, y as i32);
            for delta in ADJACENT_DELTAS {
                let pos_to_check = pos + delta;
                if pos_to_check.x < 0 || pos_to_check.y < 0 || pos_to_check.y >= matrix.len() as
                    i32 || pos_to_check.x >= matrix[0].len() as i32 {
                    continue;
                }

                let char = matrix[pos_to_check.y as usize][pos_to_check.x as usize];
                if char == '@' {
                    adjacent_rolls_count += 1;
                }
            }

            if adjacent_rolls_count < 4 {
                removable_rolls.push(pos);
            }
        }
    }

    removable_rolls
}

fn run_part_two(input_string: &str) -> usize {
    let mut removable_rolls: usize = 0;
    let mut matrix = input_into_matrix(input_string);

    loop {
        let removable_positions = get_removable_rolls_positions(&matrix);
        if removable_positions.is_empty() {
            break;
        }

        removable_rolls += removable_positions.len();
        for removable_position in removable_positions {
            matrix[removable_position.y as usize][removable_position.x as usize] = '.';
        }
    }

    removable_rolls
}

#[cfg(test)]
mod tests {
    use crate::day::day04::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 13);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(04)), 1376);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 43);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(04)), 8587);
    }
}
