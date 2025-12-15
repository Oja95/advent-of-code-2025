use crate::day::utils;
use std::collections::{HashMap, VecDeque};

pub fn run() {
    let input_string = utils::read_input(11);
    println!("{}", run_part_one(&input_string));
    println!("{}", run_part_two(&input_string));
}

fn run_part_one(input_string: &str) -> usize {
    let devices = parse_input(input_string);

    let mut stack: Vec<&str> = Vec::new();
    stack.push("you");
    let mut paths_count = 0;

    let mut current_path: Vec<&str> = Vec::new();
    while let Some(device) = stack.pop() {
        current_path.push(device);

        if device == "out" {
            paths_count += 1;
            current_path.pop();
        }

        devices.get(device).into_iter()
            .flatten()
            .for_each(|output_device|stack.push(output_device));
    }

    paths_count
}

fn parse_input(input_string: &str) -> HashMap<&str, Vec<&str>> {
    let mut devices: HashMap<&str, Vec<&str>> = HashMap::new();
    input_string.lines()
        .for_each(|line| {
            let mut split = line.split(": ");
            let label = split.next().unwrap().trim();
            let outputs: Vec<_> = split.next().unwrap().split_whitespace()
                .map(|output| output.trim())
                .collect();

            devices.insert(label, outputs);
        });
    devices
}

fn run_part_two(input_string: &str) -> usize {
    let devices = parse_input(input_string);
    let (adj, id_of, _name_of) = build_indexed_graph(&devices);
    let topo = topo_sort(&adj);

    let svr = id_of.get("svr").unwrap();
    let fft = id_of.get("fft").unwrap();
    let dac = id_of.get("dac").unwrap();
    let out = id_of.get("out").unwrap();

    // DP from each relevant source
    let ways_from_svr = count_paths_from(&adj, &topo, *svr);
    let ways_from_fft = count_paths_from(&adj, &topo, *fft);
    let ways_from_dac = count_paths_from(&adj, &topo, *dac);

    let paths_svr_fft = ways_from_svr[*fft];
    let paths_svr_dac = ways_from_svr[*dac];

    let paths_fft_dac = ways_from_fft[*dac];
    let paths_fft_out = ways_from_fft[*out];

    let paths_dac_fft = ways_from_dac[*fft];
    let paths_dac_out = ways_from_dac[*out];

    // svr -> fft -> dac -> out
    let via_fft_then_dac = paths_svr_fft * paths_fft_dac * paths_dac_out;

    // svr -> dac -> fft -> out
    let via_dac_then_fft = paths_svr_dac * paths_dac_fft * paths_fft_out;
    (via_fft_then_dac + via_dac_then_fft) as usize
}

fn build_indexed_graph<'a>(graph: &HashMap<&'a str, Vec<&'a str>>)
    -> (Vec<Vec<usize>>, HashMap<&'a str, usize>, Vec<&'a str>) {
    let mut id_of: HashMap<&'a str, usize> = HashMap::new();
    let mut name_of: Vec<&'a str> = Vec::new();

    // Collect all node names: keys and children
    for (&node, children) in graph.iter() {
        if !id_of.contains_key(node) {
            let id = id_of.len();
            id_of.insert(node, id);
            name_of.push(node);
        }
        for &child in children {
            if !id_of.contains_key(child) {
                let id = id_of.len();
                id_of.insert(child, id);
                name_of.push(child);
            }
        }
    }

    let n = id_of.len();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];

    // Build adjacency list
    for (&node, children) in graph.iter() {
        let u = id_of[&node];
        for &child in children {
            let v = id_of[&child];
            adj[u].push(v);
        }
    }

    (adj, id_of, name_of)
}

// didnt write this topo sort myself
fn topo_sort(adj: &Vec<Vec<usize>>) -> Vec<usize> {
    let n = adj.len();
    let mut indeg = vec![0usize; n];

    for u in 0..n {
        for &v in &adj[u] {
            indeg[v] += 1;
        }
    }

    let mut q = VecDeque::new();
    for u in 0..n {
        if indeg[u] == 0 {
            q.push_back(u);
        }
    }

    let mut order = Vec::with_capacity(n);
    while let Some(u) = q.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }

    // If order.len() < n, graph had a cycle. For a true DAG, it should be n.
    order
}


fn count_paths_from(adj: &Vec<Vec<usize>>, topo: &Vec<usize>, source: usize) -> Vec<usize> {
    let n = adj.len();
    let mut ways = vec![0usize; n];
    ways[source] = 1;

    for &u in topo {
        let w = ways[u];
        if w == 0 {
            continue;
        }
        for &v in &adj[u] {
            ways[v] += w;
        }
    }

    ways
}

#[cfg(test)]
mod tests {
    use crate::day::day11::{run_part_one, run_part_two};
    use crate::day::utils;

    fn example_input() -> String {
        String::from(
            "\
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out
",
        )
    }

    fn example_input_part_2() -> String {
        String::from(
            "\
svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out
",
        )
    }

    #[test]
    fn test_exercise_example_part_one() {
        assert_eq!(run_part_one(&example_input()), 5);
    }

    #[test]
    fn test_input_part_one() {
        assert_eq!(run_part_one(&utils::read_input(11)), 571);
    }

    #[test]
    fn test_exercise_example_part_two() {
        assert_eq!(run_part_two(&example_input_part_2()), 2);
    }

    #[test]
    fn test_input_part_two() {
        assert_eq!(run_part_two(&utils::read_input(11)), 511378159390560);
    }
}
