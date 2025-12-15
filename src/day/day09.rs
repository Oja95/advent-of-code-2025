use crate::day::utils;
use glam::{IVec2, UVec2};
use itertools::Itertools;
use std::cmp::{max, min};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn run() {
    let input_string = utils::read_input(09);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}


fn run_part_one(input_string: &str) -> usize {
    let mut red_tile_positions: Vec<UVec2> = Vec::new();

    input_string.lines()
        .for_each(|line| {
            let mut split = line.split(',');
            let x = split.next().unwrap().parse::<u32>().unwrap();
            let y = split.next().unwrap().parse::<u32>().unwrap();
            red_tile_positions.push(UVec2::new(x, y));
        });

    red_tile_positions.iter()
        .combinations(2)
        .map(|pair| {
            let i = area(*pair[0], *pair[1]);
            // println!("Part one: {:?} {:?}: {}", pair[0], pair[1], i);
            return i
        })
        .max().unwrap()
}

fn area(first: UVec2, second: UVec2) -> usize {
    (first.x.abs_diff(second.x) + 1) as usize * (first.y.abs_diff(second.y) + 1) as usize
}


static MOVEMENT_DELTAS: [IVec2; 4] = [
    IVec2::new(0, 1),
    IVec2::new(1, 0),
    IVec2::new(0, -1),
    IVec2::new(-1, 0),
];

fn run_part_two(input_string: &str) -> usize {
    let mut red_tiles: Vec<UVec2> = Vec::new();

    input_string.lines()
        .for_each(|line| {
            let mut split = line.split(',');
            let x = split.next().unwrap().parse::<u32>().unwrap();
            let y = split.next().unwrap().parse::<u32>().unwrap();

            red_tiles.push(UVec2::new(x, y));
        });

    let mut x_vec = red_tiles.clone().iter()
        .map(|tile| tile.x)
        .sorted()
        .collect_vec();
    x_vec.push(u32::MIN);
    x_vec.push(u32::MAX);
    x_vec.sort_unstable();
    x_vec.dedup();
    let x_compressed: HashMap<u32, u32> = x_vec.iter().enumerate().map(|(i, &n)| (n, i as u32)).collect();

    let mut y_vec = red_tiles.clone().iter()
        .map(|tile| tile.y)
        .sorted()
        .collect_vec();
    y_vec.push(u32::MIN);
    y_vec.push(u32::MAX);
    y_vec.sort_unstable();
    y_vec.dedup();
    let y_compressed: HashMap<u32, u32> = y_vec.iter()
        .enumerate()
        .map(|(i, &n)| (n, i as u32))
        .collect();

    let shrunk_tile_coords: Vec<_> = red_tiles.iter()
        .map(|tile| UVec2::new(x_compressed[&tile.x], y_compressed[&tile.y]))
        .collect();


    let mut boundary: HashSet<UVec2> = HashSet::new();
    shrunk_tile_coords.windows(2)
        .map(|slice| {
            // put all in 'inside'
            let set = all_points_between(slice[0], slice[1]);
            // println!("{:?}", set);
            set
        })
        .for_each(|points| {
            boundary.extend(points)
        });

    boundary.extend(all_points_between(shrunk_tile_coords[0], shrunk_tile_coords[shrunk_tile_coords.len() - 1]));

    // determine first outside point
    let mut min_x: u32 = u32::MAX;
    let mut min_y: u32 = u32::MAX;
    let mut max_x: u32 = 0;
    let mut max_y: u32 = 0;

    for elem in &boundary {
        min_x = min_x.min(elem.x);
        min_y = min_y.min(elem.y);
        max_x = max_x.max(elem.x);
        max_y = max_y.max(elem.y);
    }

    // Produce a 'frame' for outside -> all inside points are in this rectangle
    min_x -= 1;
    min_y -= 1;
    max_x += 1;
    max_y += 1;

    let mut outside: HashSet<UVec2> = HashSet::new();

    let mut queue = VecDeque::new();
    queue.push_back(UVec2::new(min_x, min_y));
    // bfs to find outside
    while let Some(position) = queue.pop_front() {
        // dont allow to move into boundary
        if boundary.contains(&position) {
            continue;
        }

        // visited
        if outside.contains(&position) {
            continue;
        }

        // outside min/max boundary rectangle
        if position.x < min_x || position.x > max_x || position.y < min_y || position.y > max_y {
            continue;
        }

        // add neighbour elements to queue
        for movement_delta in MOVEMENT_DELTAS {
            let new_pos = (position.as_ivec2() + movement_delta).as_uvec2();
            queue.push_back(new_pos);
        }
        outside.insert(position);
    }

    shrunk_tile_coords.iter()
        .combinations(2)
        .filter(|pair| {
            // all rectangle tiles must not be 'outside'
            let first = pair[0];
            let second = pair[1];

            let corners = rect_corners(*first, *second);

            let mut all_rect_points: HashSet<UVec2> = HashSet::new();
            corners.windows(2)
                .map(|slice| all_points_between(slice[0], slice[1]))
                .for_each(|points| {
                    all_rect_points.extend(points)
                });
            all_rect_points.extend(all_points_between(corners[0], corners[corners.len() - 1]));

            for rect_point in all_rect_points.iter() {
                if outside.contains(rect_point) {
                    return false;
                }
            }

            return true;
        })
        .map(|pair| {
            let mapped_first = UVec2::new(x_vec[pair[0].x as usize], y_vec[pair[0].y as usize]);
            let mapped_second = UVec2::new(x_vec[pair[1].x as usize], y_vec[pair[1].y as usize]);
            area(mapped_first, mapped_second)
        })
        .max().unwrap()
}

fn rect_corners(a: UVec2, b: UVec2) -> [UVec2; 4] {
    let min_x = a.x.min(b.x);
    let max_x = a.x.max(b.x);
    let min_y = a.y.min(b.y);
    let max_y = a.y.max(b.y);

    let p0 = UVec2::new(min_x, min_y);
    let p1 = UVec2::new(max_x, min_y);
    let p2 = UVec2::new(max_x, max_y);
    let p3 = UVec2::new(min_x, max_y);

    [p0, p1, p2, p3]
}


fn all_points_between(first: UVec2, second: UVec2) -> HashSet<UVec2> {
    let mut result: HashSet<UVec2> = HashSet::new();
    if first.x == second.x {
        for i in min(first.y, second.y)..=max(first.y, second.y) {
            result.insert(UVec2::new(first.x, i));
        }
    } else if first.y == second.y {
        for i in min(first.x, second.x)..=max(first.x, second.x) {
            result.insert(UVec2::new(i, first.y));
        }
    } else {
        panic!("input coords not in direct line");
    }

    result
}

#[cfg(test)]
mod tests {
    use crate::day::day09::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 50);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(09)), 4777816465);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input()), 24);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(09)), 1410501884);
    }
}
