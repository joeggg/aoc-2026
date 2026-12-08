use std::collections::{HashMap, HashSet};

use aoc_2026::run_solution;

fn main() {
    run_solution(6, 1, part_1);
}

fn part_1(data: String) -> u32 {
    let map = parse_data(data);
    let layers = get_layers(&map);
    layers
        .last()
        .map(|s| {
            if s.len() != 1 {
                panic!("Graph has no centre!")
            }
            *s.iter().last().unwrap()
        })
        .expect("Graph has no layers!")
}

fn parse_data(data: String) -> HashMap<u32, HashSet<u32>> {
    let mut map = HashMap::new();
    data.lines().for_each(|l| {
        // Split into light and its connections
        let (num_raw, conns_raw) = l.split_once("-").unwrap();
        let num = num_raw.parse().unwrap();
        conns_raw.split(",").for_each(|n| {
            let connection = n.parse().unwrap();
            // Update entries for both sides of the connection so we end up with a map where from
            // each light we can see every connection it has
            map.entry(num)
                .and_modify(|s: &mut HashSet<u32>| {
                    s.insert(connection);
                })
                .or_insert(HashSet::from([connection]));
            map.entry(connection)
                .and_modify(|s: &mut HashSet<u32>| {
                    s.insert(num);
                })
                .or_insert(HashSet::from([num]));
        });
    });
    map
}

/// Decompose the graph into 'layers' starting from the outside edge going inwards
/// The last layer should contain just a single node if the 'square' graph has a true centre
/// Definitely not the most efficient but more fun
fn get_layers(map: &HashMap<u32, HashSet<u32>>) -> Vec<HashSet<u32>> {
    let mut layers = vec![];
    let mut current_map = map.clone();
    loop {
        let start = get_edge_or_corner(&current_map);
        let mut layer = HashSet::from([start]);

        if current_map.len() == 1 {
            layers.push(layer);
            return layers;
        }

        let mut previous = start;
        let mut current = start;
        loop {
            let found = current_map.get(&current).unwrap().iter().any(|conn| {
                if current_map.get(conn).unwrap().len() < 4 && *conn != previous {
                    previous = current;
                    current = *conn;
                    layer.insert(current);
                    true
                } else {
                    false
                }
            });
            if !found {
                panic!("No loop found in layer!")
            }
            if current == start {
                break;
            }
        }

        current_map = strip_map(current_map, &layer);
        layers.push(layer);

        if current_map.is_empty() {
            break;
        }
    }
    layers
}

fn get_edge_or_corner(map: &HashMap<u32, HashSet<u32>>) -> u32 {
    for (num, conns) in map {
        if conns.len() < 4 {
            return *num;
        }
    }
    panic!("No edge or corner in graph!")
}

fn strip_map(map: HashMap<u32, HashSet<u32>>, layer: &HashSet<u32>) -> HashMap<u32, HashSet<u32>> {
    let mut new_map = map.clone();
    for light in layer {
        new_map.remove(light);
        for conns in new_map.values_mut() {
            conns.remove(light);
        }
    }
    new_map
}
