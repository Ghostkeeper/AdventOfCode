fn parse(input: String) -> (String, usize, usize) {
	let lines: Vec<&str> = input.split("\n").collect();
	let seed = lines[0].rsplitn(2, ": ").next().unwrap().to_owned();
	let start = lines[1].rsplitn(2, ": ").next().unwrap().parse::<usize>().unwrap();
	let length = lines[2].rsplitn(2, ": ").next().unwrap().parse::<usize>().unwrap();
	(seed, start, length)
}

pub fn part1(input: String) -> usize {
	let (seed, start, length) = parse(input);
	let necessary_characters = start + length;

	let mut password = seed;
	let mut n = 1;
	while password.len() < necessary_characters {
		let selection = password[(n - 1)..(n + n - 1)].to_owned();
		let addition = selection.chars().rev().collect::<String>();
		password += &addition;
		n += 1;
	}
	let answer = password[(start - 1)..(start - 1 + length)].to_owned();
	println!("ANSWER: {}", answer);
	0
}