use std::collections::HashMap;

pub fn part1(input: String) -> usize {
	let patterns = [
		"oygbvr",
		"ygbvro",
		"gbvroy",
		"bvroyg",
		"vroygb",
		"roygbv",
	];

	let mut pos = 0;
	for instruction in input.chars() {
		pos += patterns[pos % 6].find(instruction).unwrap() + 1
	}
	pos
}

pub fn part2(input: String) -> u32 {
	let mut histogram = HashMap::from([
		('r', 0),
		('o', 0),
		('y', 0),
		('g', 0),
		('b', 0),
		('v', 0),
	]);
	for instruction in input.chars() {
		*histogram.get_mut(&instruction).unwrap() += 1;
	}
	let order = ['v', 'b', 'g', 'y', 'o'];

	let mut pos = 0;
	pos += histogram.get(&'r').unwrap() * 6;
	let mut skipped = 0;
	for best_instruction in order {
		if *histogram.get(&best_instruction).unwrap() == 0 {
			skipped += 1;
			continue;
		}
		pos += 5 - skipped;
		skipped = 0;
		pos += 6 * (histogram.get(&best_instruction).unwrap() - 1);
	}
	pos
}