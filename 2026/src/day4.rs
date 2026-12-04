fn parse(input: String) -> Vec<Vec<char>> {
	let mut result = vec!();
	for line in input.split("\n") {
		result.push(line.chars().collect());
	}
	result
}

fn shortest_barcode(line: &Vec<char>) -> usize {
	'outer: for codelength in 1..line.len() {
		for offset in 0..codelength {
			let mut lockin = '?';
			for i in (offset..line.len()).step_by(codelength) {
				if lockin == '?' {
					lockin = line[i];
				} else if lockin != line[i] && line[i] != '?' {
					//Code won't fit then!
					continue 'outer;
				}
			}
		}
		return codelength
	}
	line.len()
}

pub fn part1(input: String) -> usize {
	parse(input).iter().map(shortest_barcode).sum()
}

pub fn part2(input: String) -> usize {
	let barcode = parse(input).concat();
	shortest_barcode(&barcode)
}