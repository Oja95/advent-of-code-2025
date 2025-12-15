use crate::day::utils;
use glam::UVec3;
use itertools::Itertools;
use std::collections::HashSet;

pub fn run() {
    let input_string = utils::read_input(08);
    println!("{}", run_part_one(&input_string, 1000));
    println!("{}", run_part_two(&input_string));
}

fn run_part_one(input_string: &str, connections: usize) -> usize {
    let mut positions: HashSet<UVec3> = parse_positions(input_string);

    let mut connection_groups: Vec<HashSet<UVec3>> = Vec::new();
    let mut connections_made = 0;

    let vec = closest_pairs_list(&mut positions);
    for pair in vec {
        if connections_made == connections {
            break;
        }

        connections_made += 1;
        let mut new_group: HashSet<UVec3> = connection_groups
            .iter()
            .filter(|group| group.iter().contains(&pair.0) || group.iter().contains(&pair.1))
            .flat_map(|set| set.iter())
            .copied()
            .collect();

        connection_groups
            .retain(|item| !(item.iter().contains(&pair.0) || item.iter().contains(&pair.1)));

        new_group.insert(pair.0);
        new_group.insert(pair.1);
        connection_groups.push(new_group);
    }

    connection_groups.sort_by(|a, b| b.len().cmp(&a.len()));
    connection_groups
        .iter()
        .take(3)
        .map(|group| group.len())
        .product()
}

fn parse_positions(input_string: &str) -> HashSet<UVec3> {
    let mut positions: HashSet<UVec3> = HashSet::new();
    input_string.lines().for_each(|line| {
        let mut split = line.split(",");
        let x = split.next().unwrap().parse::<u32>().unwrap();
        let y = split.next().unwrap().parse::<u32>().unwrap();
        let z = split.next().unwrap().parse::<u32>().unwrap();
        let pos = UVec3::new(x, y, z);
        positions.insert(pos);
    });
    positions
}

fn closest_pairs_list(positions: &mut HashSet<UVec3>) -> Vec<(UVec3, UVec3)> {
    positions
        .iter()
        .combinations(2)
        .map(|pair| ((*pair[0], *pair[1]), distance(*pair[0], *pair[1])))
        .sorted_by(|a, b| a.1.total_cmp(&b.1))
        .map(|pair| pair.0)
        .collect_vec()
}

pub fn distance(a: UVec3, b: UVec3) -> f32 {
    a.as_vec3().distance(b.as_vec3())
}

fn run_part_two(input_string: &str) -> usize {
    let mut positions = parse_positions(input_string);

    let mut connection_groups: Vec<HashSet<UVec3>> = Vec::new();
    for position in &positions {
        let mut new_set = HashSet::new();
        new_set.insert(*position);
        connection_groups.push(new_set);
    }


    let pairs = closest_pairs_list(&mut positions);
    for pair in pairs {
        let mut new_group: HashSet<UVec3> = connection_groups
            .iter()
            .filter(|group| group.iter().contains(&pair.0) || group.iter().contains(&pair.1))
            .flat_map(|set| set.iter())
            .copied()
            .collect();

        connection_groups
            .retain(|item| !(item.iter().contains(&pair.0) || item.iter().contains(&pair.1)));

        new_group.insert(pair.0);
        new_group.insert(pair.1);
        connection_groups.push(new_group);

        if connection_groups.len() == 1 {
            return (pair.0.x * pair.1.x) as usize;
        }
    }

    panic!("solution not found!");
}

#[cfg(test)]
mod tests {
    use crate::day::day08::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input(), 10), 40);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(08), 1000), 54600);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 25272);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(08)), 107256172);
    }
}
