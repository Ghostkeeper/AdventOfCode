use std::collections::hash_set::HashSet;

fn parse(input: String) -> Vec<Vec<char>> {
	let mut result = vec!();
	for line in input.split("\n") {
		result.push(line.chars().collect());
	}
	result
}

fn cost(grid: Vec<Vec<char>>) -> u64 {
	let mut cost = 0;
	for y in 0..grid.len() {
		for x in 0..grid[y].len() {
			cost += ((1 + y + 1000 * x) * match grid[y][x] {
				'|' => 2,
				'-' => 3,
				'F' => 5,
				'7' => 7,
				'L' => 11,
				'J' => 13,
				'.' => 0,
				'#' => 0,
				_ => panic!(),
			}) as u64;
		}
	}
	cost	
}

pub fn part1(input: String) -> u64 {
	let mut grid = parse(input);

	let mut changed = true;
	while changed {
		changed = false;

		for y in 0..grid.len() {
			for x in 0..grid[y].len() {
				if grid[y][x] != '.' {
					continue;
				}
				let blocked_above = y == 0 || ['#', 'J', 'L', '-'].contains(&grid[y - 1][x]);
				let blocked_left = x == 0 || ['#', 'J', '7', '|'].contains(&grid[y][x - 1]);
				let blocked_below = y == grid.len() - 1 || ['#', '7', 'F', '-'].contains(&grid[y + 1][x]);
				let blocked_right = x == grid[y].len() - 1 || ['#', 'F', 'L', '|'].contains(&grid[y][x + 1]);
				let connected_above = y != 0 && ['F', '7', '|'].contains(&grid[y - 1][x]);
				let connected_left = x != 0 && ['F', 'L', '-'].contains(&grid[y][x - 1]);
				let connected_below = y != grid.len() - 1 && ['J', 'L', '|'].contains(&grid[y + 1][x]);
				let connected_right = x != grid[y].len() - 1 && ['J', '7', '-'].contains(&grid[y][x + 1]);

				if (blocked_above && blocked_left) || (connected_below && connected_right) {
					grid[y][x] = 'F';
					changed = true;
				} else if (blocked_left && blocked_below) || (connected_right && connected_above) {
					grid[y][x] = 'L';
					changed = true;
				} else if (blocked_below && blocked_right) || (connected_above && connected_left) {
					grid[y][x] = 'J';
					changed = true;
				} else if (blocked_right && blocked_above) || (connected_left && connected_below) {
					grid[y][x] = '7';
					changed = true;
				} else if (blocked_left && blocked_right) || (connected_above && connected_below) {
					grid[y][x] = '|';
					changed = true;
				} else if (blocked_above && blocked_below) || (connected_left && connected_right) {
					grid[y][x] = '-';
					changed = true;
				}
			}
		}
	}

	cost(grid)
}

fn connects_to(grid: &Vec<Vec<char>>, x1: usize, y1: usize, x2: usize, y2: usize) -> bool {
	if ['#', '.'].contains(&grid[y1][x1]) || ['#', '.'].contains(&grid[y2][x2]) {
		return false;
	}
	let mut pos = (x1, y1);
	let mut direction = match grid[pos.1][pos.0] {
		'J' | 'L' | '|' => 0, //Up
		'7' | '-' => 1, //Left
		'F' => 2, //Down
		_ => panic!("Should start on a connector."),
	};
	loop {
		if pos == (x2, y2) {
			return true;
		}
		match direction {
			0 => pos.1 -= 1, //Up
			1 => pos.0 -= 1, //Left
			2 => pos.1 += 1, //Down
			3 => pos.0 += 1, //Right
			_ => panic!("Invalid direction {}", direction),
		};
		direction = match grid[pos.1][pos.0] {
			'J' => {
				match direction {
					2 => 1,
					3 => 0,
					_ => panic!("Can't approach J from direction {}", direction),
				}
			},
			'L' => {
				match direction {
					1 => 0,
					2 => 3,
					_ => panic!("Can't approach L from direction {}", direction),
				}
			},
			'7' => {
				match direction {
					0 => 1,
					3 => 2,
					_ => panic!("Can't approach 7 from direction {}", direction),
				}
			},
			'F' => {
				match direction {
					0 => 3,
					1 => 2,
					_ => panic!("Can't approach F from direction {}", direction),
				}
			},
			'|' => {
				match direction {
					0 => 0,
					2 => 2,
					_ => panic!("Can't approach | from direction {}", direction),
				}
			},
			'-' => {
				match direction {
					1 => 1,
					3 => 3,
					_ => panic!("Can't approach - from direction {}", direction),
				}
			},
			_ => {
				break; //Not a loop!
			}
		}
	}
	pos = (x1, y1);
	direction = match grid[pos.1][pos.0] {
		'J' => 1, //Left
		'|' | '7' => 2, //Down
		'L' | '-' | 'F' => 3, //Right
		_ => panic!("Should start on a connector (pos {},{})", pos.0, pos.1),
	};
	loop {
		if pos == (x2, y2) {
			return true;
		}
		match direction {
			0 => pos.1 -= 1, //Up
			1 => pos.0 -= 1, //Left
			2 => pos.1 += 1, //Down
			3 => pos.0 += 1, //Right
			_ => panic!("Invalid direction {}", direction),
		};
		direction = match grid[pos.1][pos.0] {
			'J' => {
				match direction {
					2 => 1,
					3 => 0,
					_ => panic!("Can't approach J from direction {}", direction),
				}
			},
			'L' => {
				match direction {
					1 => 0,
					2 => 3,
					_ => panic!("Can't approach L from direction {}", direction),
				}
			},
			'7' => {
				match direction {
					0 => 1,
					3 => 2,
					_ => panic!("Can't approach 7 from direction {}", direction),
				}
			},
			'F' => {
				match direction {
					0 => 3,
					1 => 2,
					_ => panic!("Can't approach F from direction {}", direction),
				}
			},
			'|' => {
				match direction {
					0 => 0,
					2 => 2,
					_ => panic!("Can't approach | from direction {}", direction),
				}
			},
			'-' => {
				match direction {
					1 => 1,
					3 => 3,
					_ => panic!("Can't approach - from direction {}", direction),
				}
			},
			_ => {
				break; //Not a loop!
			}
		}
	}

	return false;
}

pub fn part2(input: String) -> u64 {
	let mut grid = parse(input);

	let mut num_open = 0usize;
	for y in 0..grid.len() {
		for x in 0..grid[y].len() {
			if grid[y][x] == '.' {
				num_open += 1;
			}
		}
	}
	let mut changed = true;
	while changed {
		changed = false;

		for y in 0..grid.len() {
			for x in 0..grid[y].len() {
				if grid[y][x] != '.' {
					continue;
				}
				let blocked_above = y == 0 || ['#', 'J', 'L', '-'].contains(&grid[y - 1][x]);
				let blocked_left = x == 0 || ['#', 'J', '7', '|'].contains(&grid[y][x - 1]);
				let blocked_below = y == grid.len() - 1 || ['#', '7', 'F', '-'].contains(&grid[y + 1][x]);
				let blocked_right = x == grid[y].len() - 1 || ['#', 'F', 'L', '|'].contains(&grid[y][x + 1]);
				let connected_above = y != 0 && ['F', '7', '|'].contains(&grid[y - 1][x]);
				let connected_left = x != 0 && ['F', 'L', '-'].contains(&grid[y][x - 1]);
				let connected_below = y != grid.len() - 1 && ['J', 'L', '|'].contains(&grid[y + 1][x]);
				let connected_right = x != grid[y].len() - 1 && ['J', '7', '-'].contains(&grid[y][x + 1]);

				let mut possibilities = HashSet::from(['J', 'L', '7', 'F', '|', '-']);
				//Remove characters that would make a loop.
				if blocked_left || blocked_above || connected_right || connected_below || (num_open > 1 && connected_left && connected_above && connects_to(&grid, x - 1, y, x, y - 1)) {
					possibilities.remove(&'J');
				}
				if blocked_right || blocked_above || connected_left || connected_below || (num_open > 1 && connected_right && connected_above && connects_to(&grid, x + 1, y, x, y - 1)) {
					possibilities.remove(&'L');
				}
				if blocked_left || blocked_below || connected_right || connected_above || (num_open > 1 && connected_left && connected_below && connects_to(&grid, x - 1, y, x, y + 1)) {
					possibilities.remove(&'7');
				}
				if blocked_right || blocked_below || connected_left || connected_above || (num_open > 1 && connected_right && connected_below && connects_to(&grid, x + 1, y, x, y + 1)) {
					possibilities.remove(&'F');
				}
				if blocked_above || blocked_below || connected_left || connected_right || (num_open > 1 && connected_above && connected_below && connects_to(&grid, x, y - 1, x, y + 1)) {
					possibilities.remove(&'|');
				}
				if blocked_left || blocked_right || connected_above || connected_below || (num_open > 1 && connected_left && connected_right && connects_to(&grid, x - 1, y, x + 1, y)) {
					possibilities.remove(&'-');
				}

				//Check the endpoints if there's a problem there.
				let mut to_remove = vec!();
				for possibility in &possibilities {
					grid[y][x] = *possibility;
					let ends = match possibility {
						'J' => ((-1, 0), (0, -1)),
						'L' => ((1, 0), (0, -1)),
						'7' => ((-1, 0), (0, 1)),
						'F' => ((1, 0), (0, 1)),
						'|' => ((0, -1), (0, 1)),
						'-' => ((-1, 0), (1, 0)),
						_ => panic!("Unknown possibility."),
					};
					let pos0 = ((x as i32 + ends.0.0) as usize, (y as i32 + ends.0.1) as usize);
					let pos1 = ((x as i32 + ends.1.0) as usize, (y as i32 + ends.1.1) as usize);
					let pos = if grid[pos0.1][pos0.0] != '.' && grid[pos1.1][pos1.0] == '.' {
						pos1
					} else if grid[pos0.1][pos0.0] == '.' && grid[pos1.1][pos1.0] != '.' {
						pos0
					} else {
						grid[y][x] = '.';
						continue;
					};
					let subblocked_above = pos.1 == 0 || ['#', 'J', 'L', '-'].contains(&grid[pos.1 - 1][pos.0]);
					let subblocked_left = pos.0 == 0 || ['#', 'J', '7', '|'].contains(&grid[pos.1][pos.0 - 1]);
					let subblocked_below = pos.1 == grid.len() - 1 || ['#', '7', 'F', '-'].contains(&grid[pos.1 + 1][pos.0]);
					let subblocked_right = pos.0 == grid[pos.1].len() - 1 || ['#', 'F', 'L', '|'].contains(&grid[pos.1][pos.0 + 1]);
					let subconnected_above = pos.1 != 0 && ['F', '7', '|'].contains(&grid[pos.1 - 1][pos.0]);
					let subconnected_left = pos.0 != 0 && ['F', 'L', '-'].contains(&grid[pos.1][pos.0 - 1]);
					let subconnected_below = pos.1 != grid.len() - 1 && ['J', 'L', '|'].contains(&grid[pos.1 + 1][pos.0]);
					let subconnected_right = pos.0 != grid[pos.1].len() - 1 && ['J', '7', '-'].contains(&grid[pos.1][pos.0 + 1]);

					let mut subpossibilities = HashSet::from(['J', 'L', '7', 'F', '|', '-']);
					//Remove characters that would make a loop.
					if subblocked_left || subblocked_above || subconnected_right || subconnected_below || (subconnected_left && subconnected_above && connects_to(&grid, pos.0 - 1, pos.1, pos.0, pos.1 - 1)) {
						subpossibilities.remove(&'J');
					}
					if subblocked_right || subblocked_above || subconnected_left || subconnected_below || (subconnected_right && subconnected_above && connects_to(&grid, pos.0 + 1, pos.1, pos.0, pos.1 - 1)) {
						subpossibilities.remove(&'L');
					}
					if subblocked_left || subblocked_below || subconnected_right || subconnected_above || (subconnected_left && subconnected_below && connects_to(&grid, pos.0 - 1, pos.1, pos.0, pos.1 + 1)) {
						subpossibilities.remove(&'7');
					}
					if subblocked_right || subblocked_below || subconnected_left || subconnected_above || (subconnected_right && subconnected_below && connects_to(&grid, pos.0 + 1, pos.1, pos.0, pos.1 + 1)) {
						subpossibilities.remove(&'F');
					}
					if subblocked_above || subblocked_below || subconnected_left || subconnected_right || (subconnected_above && subconnected_below && connects_to(&grid, pos.0, pos.1 - 1, pos.0, pos.1 + 1)) {
						subpossibilities.remove(&'|');
					}
					if subblocked_left || subblocked_right || subconnected_above || subconnected_below || (subconnected_left && subconnected_right && connects_to(&grid, pos.0 - 1, pos.1, pos.0 + 1, pos.1)) {
						subpossibilities.remove(&'-');
					}
					if subpossibilities.is_empty() {
						to_remove.push(*possibility);
					}
					grid[y][x] = '.';
				}
				for removed in to_remove {
					possibilities.remove(&removed);
				}
				if possibilities.len() == 1 {
					grid[y][x] = *possibilities.iter().next().unwrap();
					num_open -= 1;
					changed = true;
				}
				if possibilities.len() == 0 {
					panic!("No possible solution!");
				}
			}
		}
	}

	cost(grid)
}