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

fn create_grid(mut graph: HashMap<usize, HashSet<usize>>) -> Vec<Vec<usize>> {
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

	grid
}

pub fn part1(input: String) -> usize {
	let graph = parse(input);
	let grid = create_grid(graph);

	grid[grid.len() / 2][grid[0].len() / 2]
}

fn coords_of(node: usize, grid: &Vec<Vec<usize>>) -> (usize, usize) {
	for x in 0..grid.len() {
		for y in 0..grid[x].len() {
			if grid[x][y] == node {
				return (x, y);
			}
		}
	}
	panic!("Couldn't find {} in the grid", node);
}

pub fn part2(input: String) -> usize {
	let graph = parse(input);
	let grid = create_grid(graph);

	let pos1 = coords_of(1, &grid);
	let pos2 = coords_of(2, &grid);
	let pos3 = coords_of(3, &grid);

	let translation = (47 - pos1.0 as i32, 30 - pos1.1 as i32);
	let delta12 = (pos1.0 as i32 - pos2.0 as i32, pos1.1 as i32 - pos2.1 as i32);
	let target_delta12 = (47i32 - 29, 30i32 - 59);
	let delta13 = (pos1.0 as i32 - pos3.0 as i32, pos1.1 as i32 - pos3.1 as i32);
	let target_delta13 = (47i32 - 56, 30i32 - 35);

	//Run this program a bunch of times until the random orientation of the grid happens to match up to this.
	assert_eq!(delta12, target_delta12);
	assert_eq!(delta13, target_delta13);
	let pos2026 = coords_of(2026, &grid);

	let result = (pos2026.0 as i32 + translation.0, pos2026.1 as i32 + translation.1);
	println!("RESULT: {:?}", result);
	0
}