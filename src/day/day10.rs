use crate::day::utils;
use itertools::Itertools;

pub fn run() {
    let input_string = utils::read_input(10);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}

#[derive(Debug)]
struct Machine {
    lights: Vec<Light>,
    buttons: Vec<Button>
}

impl Machine {
    fn new() -> Self {
        Self {
            lights: Vec::new(),
            buttons: Vec::new(),
        }
    }

    fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    fn add_button(&mut self, button: Button) {
        self.buttons.push(button);
    }

    fn target_mask(&self) -> u64 {
        let mut mask = 0u64;

        for (i, light) in self.lights.iter().enumerate() {
            if light.target_state {
                mask |= 1 << i;
            }
        }

        mask
    }
}

#[derive(Debug)]
struct Button {
    toggle_states: Vec<usize>
}

impl Button {
    fn to_mask(&self) -> u64 {
        let mut mask = 0u64;

        for &idx in &self.toggle_states {
            mask |= 1 << idx;
        }

        mask
    }

    fn vector(&self, joltages_counters: usize) -> Vec<usize> {
        let mut button_vector = vec![0; joltages_counters];
        self.toggle_states.iter()
            .for_each(|state| button_vector[*state] = 1);
        button_vector
    }
}

#[derive(Debug)]
struct Light {
    target_state: bool,
    target_joltage: usize
}

fn run_part_one(input_string: &str) -> usize {
    let machines = parse_input(input_string);

    let mut total_presses = 0;
    for machine in machines {
        let mut least_presses_per_machine = usize::MAX;
        let candidates: Vec<_> = machine.buttons.iter().powerset().collect();
        for buttons_candidate in candidates {
            let mut state = 0u64;
            for button in &buttons_candidate {
                state ^= button.to_mask();
            }

            if state == machine.target_mask() {
                least_presses_per_machine = least_presses_per_machine.min(buttons_candidate.len());
            }
        }

        total_presses += least_presses_per_machine;
    }

    total_presses
}

fn parse_input(input_string: &str) -> Vec<Machine> {
    let mut machines: Vec<Machine> = Vec::new();
    input_string.lines()
        .for_each(|line| {
            let mut machine = Machine::new();

            let chunks: Vec<_> = line.split_whitespace().collect();
            chunks[0][1..chunks[0].len() - 1]
                .chars()
                .map(|c| c == '#')
                .zip(chunks.last().unwrap()[1..chunks.last().unwrap().len() - 1]
                    .split(",")
                    .map(|c| c.parse::<usize>().unwrap()))
                .for_each(|pair| {
                    machine.add_light(Light { target_state: pair.0, target_joltage: pair.1 })
                });

            for i in 1..chunks.len() - 1 {
                let button_toggles: Vec<_> = chunks[i][1..chunks[i].len() - 1].split(",")
                    .map(|c| c.parse::<usize>().unwrap())
                    .collect();

                machine.add_button(Button { toggle_states: button_toggles });
            }

            machines.push(machine);
        });
    machines
}

fn run_part_two(input_string: &str) -> usize {
    let mut total_button_clicks = 0;

    let machines = parse_input(input_string);
    for machine in machines {
        let button_vectors: Vec<Vec<usize>> = machine.buttons.iter()
            .map(|button| { button.vector(machine.lights.len()) })
            .collect();
        let target_state: Vec<usize> = machine.lights.iter()
            .map(|light| light.target_joltage)
            .collect();

        match solve_min_presses_with_good_lp(&target_state, &button_vectors) {
            Ok(presses_per_button) => {
                let total_presses: i64 = presses_per_button.iter().sum();
                total_button_clicks += total_presses as usize;
                println!("Total presses: {}", total_presses);
                println!("Presses per button: {:?}", presses_per_button);

            }
            Err(e) => {
                eprintln!("No solution or solver error: {e}");
            }
        }

    }

    total_button_clicks
}

use good_lp::{default_solver, variable, Expression, ProblemVariables, Solution, SolverModel};

fn solve_min_presses_with_good_lp(
    target_state: &[usize],
    button_vectors: &[Vec<usize>],
) -> Result<Vec<i64>, Box<dyn std::error::Error>> {
    let m = target_state.len();
    let n = button_vectors.len();

    let mut vars = ProblemVariables::new();

    let mut x_vars = Vec::with_capacity(n);
    for _ in 0..n {
        let x_i = vars.add(variable().integer().min(0.0));
        x_vars.push(x_i);
    }

    let mut objective: Expression = 0.0.into();
    for &x_i in &x_vars {
        objective = objective + x_i;
    }

    let mut model = vars.minimise(objective).using(default_solver);

    // constraints
    for light_idx in 0..m {
        let mut lhs: Expression = 0.0.into();

        for (button_idx, &x_i) in x_vars.iter().enumerate() {
            let coeff = button_vectors[button_idx][light_idx] as f64;
            if coeff != 0.0 {
                lhs = lhs + coeff * x_i;
            }
        }

        model = model.with(lhs.eq(target_state[light_idx] as f64));
    }

    let solution = model.solve()?;
    let presses: Vec<i64> = x_vars
        .iter()
        .map(|&x_i| solution.value(x_i).round() as i64)
        .collect();

    Ok(presses)
}



#[cfg(test)]
mod tests {
    use crate::day::day10::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 7);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(10)), 571);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 33);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(10)), 20869);
    }
}
