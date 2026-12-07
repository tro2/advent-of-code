use std::collections::{HashMap, HashSet};
use std::collections::{VecDeque};

pub fn part01(input: &str) -> usize {
    let graph = parse_input(input);

    let side_len = graph.len().isqrt();

    // run bfs from each corner, keeping track of the distance to each corner for each node
    // that is distance 40? away
    // the center node is the only one that is equidistant from each corner
    let corners: Vec<_> = graph
        .iter()
        .filter_map(|(k, v)| (v.len() == 2).then_some(*k))
        .map(|corner| find_nodes_n_away(&graph, corner, side_len - 1))
        .take(4)
        .collect();

    assert_eq!(corners.len(), 4);

    let candidate: HashSet<usize> = corners[1..]
        .iter()
        .fold(corners[0].clone(), |acc, set| {
            acc.intersection(set).copied().collect()
        });

    assert_eq!(candidate.len(), 1);
    *candidate.iter().next().unwrap()
}

pub fn part02(input: &str) -> usize {
    let _ = input;
    0
}

fn parse_input(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut nodes: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in input.lines() {
        // lines are in format `a-b,c,d,e`, where those are numbers,
        // and a max of 4 post-dash, minimum of 1
        let (id, connections) = extract_nums(line);

        for &other_id in &connections {
            nodes.entry(id).or_default().insert(other_id);
            nodes.entry(other_id).or_default().insert(id);
        }
    }

    nodes
}

fn extract_nums(line: &str) -> (usize, Vec<usize>) {
    let (id, connections) = line.split_at(line.find("-").unwrap());

    let id = id.parse::<usize>().unwrap();

    let connection_list = connections[1..]
        .split(',')
        .map(|s| s.parse::<usize>().unwrap())
        .collect();

    (id, connection_list)
}

fn find_nodes_n_away(
    graph: &HashMap<usize, HashSet<usize>>,
    corner: usize,
    distance: usize
) -> HashSet<usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(corner, 0usize);
    queue.push_back(corner);

    while let Some(vertex) = queue.pop_front() {
        let distance = *distances.get(&vertex).unwrap();

        for &neighbor in &graph[&vertex] {
            if !distances.contains_key(&neighbor) {
                distances.insert(neighbor, distance + 1);
                queue.push_back(neighbor)
            }
        }
    }

    distances
        .iter()
        .filter_map(|(k, v)| (*v == distance).then_some(*k))
        .collect()
}

#[cfg(test)]
mod day06_tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../inputs/example.txt");
    const INPUT: &str = include_str!("../inputs/input.txt");

    #[test]
    fn part01_example() {
        assert_eq!(part01(EXAMPLE), 6)
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), 1352)
    }

    #[test]
    fn part02_example() {
        assert_eq!(part02(EXAMPLE), 0)
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), 0)
    }

    #[test]
    fn test_extract_nums() {
        assert_eq!(extract_nums("5-7,6,2"), (5, vec![7, 6, 2]));
        assert_eq!(extract_nums("9-2,4"), (9, vec![2, 4]));
        assert_eq!(extract_nums("3-1"), (3, vec![1]));
        assert_eq!(extract_nums("1009-900,953,28"), (1009, vec![900, 953, 28]));
        assert_eq!(extract_nums("1627-1651,298"), (1627, vec![1651, 298]));
        assert_eq!(extract_nums("848-314"), (848, vec![314]));
        assert_eq!(extract_nums("1009-6,900,953,28"), (1009, vec![6, 900, 953, 28]));
    }

    #[test]
    fn test_parse_example() {
        let graph = parse_input(EXAMPLE);
        let expected_graph: HashMap<usize, HashSet<usize>> = HashMap::from([
            (1, HashSet::from([3, 4, 6])),
            (2, HashSet::from([5, 9])),
            (3, HashSet::from([1, 8])),
            (4, HashSet::from([1, 9])),
            (5, HashSet::from([2, 6, 7])),
            (6, HashSet::from([1, 5, 8, 9])),
            (7, HashSet::from([5, 8])),
            (8, HashSet::from([3, 6, 7])),
            (9, HashSet::from([2, 4, 6])),
        ]);
        assert_eq!(graph, expected_graph);
    }

    #[test]
    fn find_input_dimensions() {
        // graph contains the nodes 1-1680, and 2026
        // size = 1681, side-len = 41
        // 4 corner nodes (2 edges)
        // 39 * 4 border nodes (3 edges)
        // 1681 - 4 - 39 * 4 interior nodes (4 edges)

        let graph = parse_input(INPUT);

        assert_eq!(graph.len(), 1681);

        let largest_node = graph.keys().max().unwrap().clone();
        assert_eq!(largest_node, 2026);

        // check that input contains all the ids from 1 to the largest (except 2026)
        let missing: Vec<usize> = (1..1680)
            .filter(|id| !graph.contains_key(&id))
            .collect();
        assert_eq!(missing, vec![]);

        // check that the expected node edges counts are there
        let corner_nodes = graph
            .values().filter(|ids| ids.len() == 2).count();
        let border_nodes = graph
            .values().filter(|ids| ids.len() == 3).count();
        let interior_nodes = graph
            .values().filter(|ids| ids.len() == 4).count();

        assert_eq!(
            (corner_nodes, border_nodes, interior_nodes),
            (4, 39 * 4, 1681 - 4 - 39 * 4)
        )
    }

    #[test]
    fn bfs_example() {
        let graph = parse_input(EXAMPLE);

        let two_away = find_nodes_n_away(&graph, 4, 2);

        assert_eq!(two_away, HashSet::from([2, 3, 6]));
    }

    #[test]
    fn bfs_input() {
        let graph = parse_input(INPUT);

        let (vertex, _) = graph
            .iter()
            .find(|(_, connections)| connections.len() == 2)
            .unwrap();

        let forty_away = find_nodes_n_away(&graph, *vertex, 40)
            .len();

        assert_eq!(forty_away, 41);
    }
}
