fn parse(input: String) -> Vec<Vec<char>> {
	let mut result = vec!();
	for line in input.split("\n") {
		result.push(line.chars().collect());
	}
	result
}

pub fn part1(input: String) -> u32 {
	let grid = parse(input);
	let mut found_squares = 0;
	for x0 in 0..(grid[0].len() - 1) {
		for y0 in 0..(grid.len() - 1) {
			if grid[y0][x0] != '#' {
				continue;
			}
			for x1 in (x0 + 1)..(grid[0].len()) {
				if grid[y0][x1] != '#' {
					continue;
				}
				let y1 = y0 + x1 - x0;
				if y1 >= grid.len() {
					break; //Out of bounds. Any bigger squares will be too.
				}
				if grid[y1][x0] != '#' {
					continue;
				}
				if grid[y1][x1] != '#' {
					continue;
				}
				found_squares += 1;
			}
		}
	}
	found_squares
}

pub fn part2(input: String) -> u32 {
	let grid = parse(input);
	let mut found_squares = 0;
	for x0 in 0..(grid[0].len() - 1) {
		for y0 in 0..(grid.len() - 1) {
			if grid[y0][x0] != '#' {
				continue;
			}
			for x1 in (x0 + 1)..(grid[0].len()) {
				let dx = x1 - x0;
				for y1 in y0..grid.len() {
					let dy = y1 - y0;
					if y0 + dy >= grid.len() || x0 + dx >= grid[0].len() {
						continue;
					}
					if grid[y0 + dy][x0 + dx] != '#' {
						continue;
					}
					if y0 + dy + dx >= grid.len() || dy > x0 + dx || x0 + dx - dy >= grid[0].len() {
						continue;
					}
					if grid[y0 + dy + dx][x0 + dx - dy] != '#' {
						continue;
					}
					if dy > x0 {
						continue;
					}
					if grid[y0 + dx][x0 - dy] != '#' {
						continue;
					}
					found_squares += 1;
				}
			}
		}
	}
	found_squares
}