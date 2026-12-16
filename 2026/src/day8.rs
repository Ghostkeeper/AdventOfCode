fn parse(input: String) -> (String, usize, usize) {
	let lines: Vec<&str> = input.split("\n").collect();
	let seed = lines[0].rsplitn(2, ": ").next().unwrap().to_owned();
	let start = lines[1].rsplitn(2, ": ").next().unwrap().parse::<usize>().unwrap();
	let length = lines[2].rsplitn(2, ": ").next().unwrap().parse::<usize>().unwrap();
	(seed, start, length)
}

fn generate(seed: &String, length: usize) -> String {
	let mut n = 1;
	let mut password = seed.clone();
	while password.len() < length {
		let addition = password[(n - 1)..(n + n - 1)].chars().rev().collect::<String>();
		password += &addition;
		n += 1;
	}
	password
}

pub fn part1(input: String) -> usize {
	let (seed, start, length) = parse(input);
	let necessary_characters = start + length;

	let password = generate(&seed, necessary_characters);
	let answer = password[(start - 1)..(start - 1 + length)].to_owned();
	println!("ANSWER: {}", answer);
	0
}

pub fn part2(input: String) -> usize {
	let (seed, mut start, length) = parse(input);
	start += 100_000_000_000_000;
	let necessary_characters = start + length;

	let mut n = 1;
	let mut sim_length = seed.len();
	while sim_length < necessary_characters {
		sim_length += n;
		n += 1;
	}
	sim_length -= n - 1;
	println!("Sim length before last copy: {}, N={}", sim_length, n);

	let to_generate = n * 2;
	let password = generate(&seed, to_generate);
	println!("Password length: {}", password.len());

	



	println!("ANSWER: {}", "?");
	0
}