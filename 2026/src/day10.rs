use std::cmp::Ordering;
use std::collections::BinaryHeap;

fn parse(input: String) -> Vec<(Vec<Vec<char>>, Vec<(usize, usize)>, Vec<(usize, usize)>)> {
	let mut regions = vec!();

	for region in input.split("\n\n") {
		let mut grid = vec!();
		let mut robots = vec!();
		let mut targets = vec!();
		for (y, line) in region.split("\n").enumerate() {
			let mut line_vec = vec!();
			for (x, character) in line.chars().enumerate() {
				if character == '@' {
					robots.push((x, y));
					line_vec.push('.');
				} else if character == 'S' {
					targets.push((x, y));
					line_vec.push('.');
				} else {
					line_vec.push(character);
				}
			}
			grid.push(line.chars().collect());
		}
		regions.push((grid, robots, targets));
	}

	regions
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct Robot {
	pos: (usize, usize),
	target: (usize, usize),
}

impl Ord for Robot {
	fn cmp(&self, other: &Self) -> Ordering {
		let my_dist = (self.pos.0 as i32 - self.target.0 as i32).abs() + (self.pos.1 as i32 - self.target.1 as i32).abs();
		let their_dist = (other.pos.0 as i32 - other.target.0 as i32).abs() + (other.pos.1 as i32 - other.target.1 as i32).abs();
		my_dist.cmp(&their_dist)
	}
}

impl PartialOrd for Robot {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

pub fn part1(input: String) -> u32 {
	let regions = parse(input);
	println!("Regions: {:?}", regions);

	for (grid, robots, targets) in regions {
		
	}

	0
}