use pathfinding::num_traits::abs;
use crate::day::utils;

pub fn run() {
    let input_string = utils::read_input(01);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}


fn run_part_one(input_string: &str) -> usize {
    let mut pos: isize = 50;
    let mut dial_at_zero = 0;
    input_string
        .lines()
        .map(|line| parse_instruction(line).unwrap())
        .for_each(|delta| {
            pos = (pos + delta).rem_euclid(100);
            if pos == 0 {
                dial_at_zero += 1;
            }
        });

    dial_at_zero
}

fn run_part_two(input_string: &str) -> usize {
    let mut pos: isize = 50;
    let mut dial_passed_zero = 0;
    input_string
        .lines()
        .map(|line| parse_instruction(line).unwrap())
        .for_each(|clicks| {
            dial_passed_zero += abs(clicks / 100) as usize;
            if pos == 0
                || pos + clicks % 100 < 0
                || pos + clicks % 100 > 100
            {
                dial_passed_zero += 1;
            }

            pos = (pos + clicks).rem_euclid(100);
        });

    dial_passed_zero
}

fn parse_instruction(s: &str) -> Option<isize> {
    let (first, rest) = s.split_at(1);

    let direction = first.chars().next()?;
    let clicks: isize = rest.parse().ok()?;

    match direction {
        'L' => Some(-clicks),
        'R' => Some(clicks),
        _ => panic!(),
    }
}

#[cfg(test)]
mod tests {
    use crate::day::day01::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
",
        )
    }

    fn example_input_2() -> String {
        String::from(
            "\
R51
R100
R300
L150
L100
R151
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 3);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(01)), 1195);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 6);
    }

    #[test]
    fn test_exercise_example_2_part_two() {
        assert_eq!(run_part_two(&example_input_2()), 10);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(01)), 6770);
    }
}
