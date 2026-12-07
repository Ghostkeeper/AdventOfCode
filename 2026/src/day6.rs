use std::collections::hash_map::HashMap;
use std::collections::hash_set::HashSet;

fn parse(input: String) -> HashMap<usize, HashSet<usize>> {
	let mut result = HashMap::new();

	for line in input.split("\n") {
		let parts: Vec<&str> = line.split("-").collect();
		let this_node = parts[0].parse::<usize>().unwrap();
		if !result.contains_key(&this_node) {
			result.insert(this_node, HashSet::new());
		}
		for other_node_str in parts[1].split(",") {
			let other_node = other_node_str.parse::<usize>().unwrap();
			if !result.contains_key(&other_node) {
				result.insert(other_node, HashSet::new());
			}
			result.get_mut(&this_node).unwrap().insert(other_node);
			result.get_mut(&other_node).unwrap().insert(this_node);
		}
	}

	result //Adjacency graph
}

pub fn part1(input: String) -> usize {
	let mut graph = parse(input);
	let orig_graph = graph.clone();

	let width = graph.len().isqrt();
	let mut grid = vec!();

	for (node, neighbours) in orig_graph.iter() {
		if neighbours.len() == 2 {
			grid.push(vec!());
			grid[0].push(*node);
			for neighbour in neighbours.iter() {
				graph.get_mut(neighbour).unwrap().remove(node);
			}
			break;
		}
	}
	for row in 0..width {
		if row != 0 {
			grid.push(vec!());
		}
		for column in 0..width {
			if column == 0 && row == 0 {
				continue;
			}
			let previous_node = if column > 0 { grid[row][column - 1] } else { grid[row - 1][column] };
			for node in graph.get(&previous_node).unwrap().clone() {
				let neighbours = graph.get(&node).unwrap().clone();
				if neighbours.len() >= 3 { //Going down rather than right. Skip!
					continue;
				}
				if row > 0 && !orig_graph.get(&node).unwrap().contains(&grid[row - 1][column]) {
					continue; //Wrong direction!
				}
				grid[row].push(node);
				graph.get_mut(&previous_node).unwrap().remove(&node);
				for neighbour in neighbours.iter() {
					graph.get_mut(neighbour).unwrap().remove(&node);
				}
				break;
			}
		}
	}

	grid[width / 2][width / 2]
}