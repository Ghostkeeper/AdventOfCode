use std::collections::HashMap;

pub fn part1(input: String) -> usize {
	let patterns = HashMap::from([
		(0, "oygbvr"),
		(1, "ygbvro"),
		(2, "gbvroy"),
		(3, "bvroyg"),
		(4, "vroygb"),
		(5, "roygbv"),
	]);

	let mut pos = 0;
	for instruction in input.chars() {
		pos += patterns.get(&(pos % 6)).unwrap().find(instruction).unwrap() + 1
	}
	pos
}

