use std::collections::HashMap;

fn parse(input: String) -> Vec<u32> {
	input.split("\n").map(|l: &str| l.parse::<u32>().unwrap()).collect()
}

pub fn part1(input: String) -> u32 {
	let categories = parse(input);

	let mut histogram = HashMap::new();
	for category in categories {
		if !histogram.contains_key(&category) {
			histogram.insert(category, 0u32);
		}
		*histogram.get_mut(&category).unwrap() += 1;
	}

	let mut keyvals: Vec<(&u32, &u32)> = histogram.iter().collect();
	keyvals.sort_by(|a, b| b.1.cmp(a.1));

	keyvals[0].0 * keyvals[1].0 * keyvals[2].0
}