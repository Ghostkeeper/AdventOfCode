use regex::Regex;
use std::collections::hash_map::HashMap;

type Callback = Box<dyn Fn(&Registry) -> (i32, i32)>;
struct Registry {
	callbacks: HashMap<String, Callback>,
}
impl Registry {
	fn call(&self, key: &String) -> (i32, i32) {
		self.callbacks.get(key).map(|callback| callback(self)).unwrap()
	}
}

fn parse(input: String) -> Registry {
	let mut callbacks: HashMap<String, Callback> = HashMap::new();

	let absolute_re = Regex::new(r"^(?<name>[A-Z]+) is at (?<x>\d+),(?<y>\d+)$").unwrap();
	let relative_re = Regex::new(r"^(?<name>[A-Z]+) is (?<x>[0-9+-]+),(?<y>[0-9+-]+) from (?<other>[A-Z]+)$").unwrap();
	let between_re = Regex::new(r"^(?<name>[A-Z]+) is between (?<a>[A-Z]+) and (?<b>[A-Z]+)$").unwrap();

	for line in input.split("\n") {
		let absolute_caps = absolute_re.captures(line);
		if absolute_caps.is_some() {
			let captures = absolute_caps.unwrap();
			let key = captures["name"].to_owned();
			let x = captures["x"].parse::<i32>().unwrap();
			let y = captures["y"].parse::<i32>().unwrap();
			callbacks.insert(key, Box::new(move |_| (x, y)));
			continue;
		}
		let relative_caps = relative_re.captures(line);
		if relative_caps.is_some() {
			let captures = relative_caps.unwrap();
			let key = captures["name"].to_owned();
			let x = captures["x"].parse::<i32>().unwrap();
			let y = captures["y"].parse::<i32>().unwrap();
			let other = captures["other"].to_owned();
			callbacks.insert(key, Box::new(move |registry| {
				let other_pos = registry.call(&other);
				(other_pos.0 + x, other_pos.1 + y)
			}));
			continue;
		}
		let between_caps = between_re.captures(line);
		if between_caps.is_some() {
			let captures = between_caps.unwrap();
			let key = captures["name"].to_owned();
			let a = captures["a"].to_owned();
			let b = captures["b"].to_owned();
			callbacks.insert(key, Box::new(move |registry| {
				let a_pos = registry.call(&a);
				let b_pos = registry.call(&b);
				((a_pos.0 + b_pos.0) / 2, (a_pos.1 + b_pos.1) / 2)
			}));
			continue;
		}
	}

	Registry { callbacks }
}

pub fn part1(input: String) -> u32 {
	let registry = parse(input);

	let answer = registry.call(&"SHOVEL".to_owned());
	println!("ANSWER: {},{}", answer.0, answer.1);
	0
}