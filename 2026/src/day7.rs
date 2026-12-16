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

#[derive(Debug)]
enum Relation {
	Absolute(i32, i32),
	Relative(i32, i32, String),
	Between(String, String),
}

struct Equation {
	coefficients: HashMap<String, f64>,
	position: (f64, f64),
}

/// Simplify equation A on B and the given node.
fn simplify(a: &mut Equation, b: &Equation, node: &str) {
	let coefficient = a.coefficients.get(node).copied();
	if coefficient.is_some() && coefficient.unwrap().abs() >= 1e-9 {
		for (other, other_coefficient) in &b.coefficients {
			*a.coefficients.entry(other.clone()).or_insert(0.0) -= other_coefficient * coefficient.unwrap();
		}
		a.position.0 -= b.position.0 * coefficient.unwrap();
		a.position.1 -= b.position.1 * coefficient.unwrap();
	}
}

pub fn part2(input: String) -> u32 {
	let absolute_re = Regex::new(r"^(?<name>[A-Z]+) is at (?<x>\d+),(?<y>\d+)$").unwrap();
	let relative_re = Regex::new(r"^(?<name>[A-Z]+) is (?<x>[0-9+-]+),(?<y>[0-9+-]+) from (?<other>[A-Z]+)$").unwrap();
	let between_re = Regex::new(r"^(?<name>[A-Z]+) is between (?<a>[A-Z]+) and (?<b>[A-Z]+)$").unwrap();

	let mut relations = vec!();

	for line in input.split("\n") {
		let absolute_caps = absolute_re.captures(line);
		if absolute_caps.is_some() {
			let captures = absolute_caps.unwrap();
			let key = captures["name"].to_owned();
			let x = captures["x"].parse::<i32>().unwrap();
			let y = captures["y"].parse::<i32>().unwrap();
			relations.push((key, Relation::Absolute(x, y)));
			continue;
		}
		let relative_caps = relative_re.captures(line);
		if relative_caps.is_some() {
			let captures = relative_caps.unwrap();
			let key = captures["name"].to_owned();
			let x = captures["x"].parse::<i32>().unwrap();
			let y = captures["y"].parse::<i32>().unwrap();
			let other = captures["other"].to_owned();
			relations.push((key, Relation::Relative(x, y, other)));
			continue;
		}
		let between_caps = between_re.captures(line);
		if between_caps.is_some() {
			let captures = between_caps.unwrap();
			let key = captures["name"].to_owned();
			let a = captures["a"].to_owned();
			let b = captures["b"].to_owned();
			relations.push((key, Relation::Between(a, b)));
			continue;
		}
	}

	let mut equations: HashMap<String, Equation> = HashMap::new();
	for (node, relation) in &relations {
		let mut equation = match relation {
			Relation::Absolute(x, y) => Equation {
				coefficients: HashMap::from([(node.clone(), 1.0)]),
				position: (*x as f64, *y as f64),
			},
			Relation::Relative(x, y, other ) => Equation {
				//Node is 1 * delta, other is -1 * delta.
				coefficients: HashMap::from([(node.clone(), 1.0), (other.clone(), -1.0)]),
				position: (*x as f64, *y as f64),
			},
			Relation::Between(a, b) => Equation {
				//Node is 2 * delta (=0), but A and B are negative, placing them in relation to each other only!
				coefficients: HashMap::from([(node.clone(), 2.0), (a.clone(), -1.0), (b.clone(), -1.0)]),
				position: (0.0, 0.0),
			}
		};
		
		for (node, other_row) in &equations {
			simplify(&mut equation, other_row, node);
		}

		if let Some((node, c1)) = equation.coefficients.iter().find(|(_, v)| v.abs() >= 1e-9).map(|(k, v)| (k.clone(), *v)) {
			for v in equation.coefficients.values_mut() {
				*v /= c1;
			}
			equation.position.0 /= c1;
			equation.position.1 /= c1;
			for other_equation in equations.values_mut() {
				simplify(other_equation, &equation, &node);
			}
			equations.insert(node, equation);
		}
	}

	println!("ANSWER: {},{}", equations["X"].position.0 as i32, equations["X"].position.1 as i32);
	0
}