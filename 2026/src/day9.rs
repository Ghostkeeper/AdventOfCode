fn parse(input: String) -> Vec<Vec<char>> {
	let mut result = vec!();
	for line in input.split("\n") {
		result.push(line.chars().collect());
	}
	result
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

				if x == 1 && y == 0 {
					println!("Connected left: {}, below: {}", connected_left, connected_below);
				}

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

	for y in 0..grid.len() {
		for x in 0..grid[y].len() {
			print!("{}", grid[y][x]);
		}
		print!("\n");
	}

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