use crate::day::utils;

pub fn run() {
    let input_string = utils::read_input(12);
    println!("{}", run_part_one(&input_string));
}

struct Tree {
    dimensions: (usize, usize),
    quantities: Vec<usize>
}

impl Tree {
    fn area(&self) -> usize {
        self.dimensions.0 * self.dimensions.1
    }
}

fn run_part_one(input_string: &str) -> usize {
    let mut ok_count = 0;

    let sanitized = input_string.replace("\r\n", "\n");
    let mut chunks: Vec<_> = sanitized.split("\n\n").collect();
    let grids = chunks.pop();
    let mut trees: Vec<Tree> = Vec::new();
    
    grids.unwrap().lines()
        .for_each(|line| {
            let mut split = line.split(":");
            let dimensions = split.next().unwrap();
            let mut split1 = dimensions.split("x");
            let width = split1.next().unwrap().parse::<usize>().unwrap();
            let height = split1.next().unwrap().parse::<usize>().unwrap();

            let quantities: Vec<usize> = split.next().unwrap().split_whitespace()
                .map(|item| item.trim().parse::<usize>().unwrap())
                .collect();

            trees.push(Tree { dimensions: (width, height), quantities});
        });

    for tree in trees {
        let mut total_shapes_area = 0;
        tree.quantities.iter().enumerate()
            .for_each(|(_index, quantity)| {
                total_shapes_area += quantity * 9;
            });

        if total_shapes_area <= tree.area() {
            ok_count += 1;
        }
    }

    ok_count
}


#[cfg(test)]
mod tests {
    use crate::day::day12::run_part_one;
    use crate::day::utils;

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(12)), 414);
    }
}
