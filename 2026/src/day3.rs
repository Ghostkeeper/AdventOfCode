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