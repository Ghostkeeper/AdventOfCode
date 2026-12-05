use regex::Regex;
use std::collections::hash_set::HashSet;

#[derive(Copy, Clone, Debug, PartialEq)]
enum Operator {
	Append(u32),
	Multiply(u32),
	Divide(u32),
	Replace(u32, u32),
	Octal,
	Backspace,
}

fn parse(input: String) -> Vec<Operator> {
	let mut result = vec!();
	let append_re = Regex::new(r"^\[(?<op>\d)\]$").unwrap();
	let multiply_re = Regex::new(r"^\[\*(?<op>\d+)\]$").unwrap();
	let divide_re = Regex::new(r"^\[/(?<op>\d+)\]$").unwrap();
	let replace_re = Regex::new(r"^\[(?<lh>\d)->(?<rh>\d)\]$").unwrap();
	for part in input.split(" ") {
		if append_re.is_match(part) {
			let operand = &(append_re.captures(part).unwrap())["op"];
			let operand_n = operand.parse::<u32>().unwrap();
			result.push(Operator::Append(operand_n));
		} else if multiply_re.is_match(part) {
			let operand = &(multiply_re.captures(part).unwrap())["op"];
			let operand_n = operand.parse::<u32>().unwrap();
			result.push(Operator::Multiply(operand_n));
		} else if divide_re.is_match(part) {
			let operand = &(divide_re.captures(part).unwrap())["op"];
			let operand_n = operand.parse::<u32>().unwrap();
			result.push(Operator::Divide(operand_n));
		} else if replace_re.is_match(part) {
			let lh = &(replace_re.captures(part).unwrap())["lh"];
			let lh_n = lh.parse::<u32>().unwrap();
			let rh = &(replace_re.captures(part).unwrap())["rh"];
			let rh_n = rh.parse::<u32>().unwrap();
			result.push(Operator::Replace(lh_n, rh_n));
		} else if part == "[oct]" {
			result.push(Operator::Octal);
		} else if part == "[bksp]" {
			result.push(Operator::Backspace);
		} else {
			panic!("Unknown operator: {}", part);
		}
	}
	result
}

fn apply(num: u32, operator: Operator) -> u32 {
	match operator {
		Operator::Append(operand) => {
			return num * 10 + operand;
		},
		Operator::Multiply(operand) => {
			return num * operand;
		},
		Operator::Divide(operand) => {
			return num / operand;
		},
		Operator::Replace(lh, rh) => {
			if num == lh {
				return rh;
			}
			let diff = rh as i32 - lh as i32;
			let mut magnitude = 10i32;
			let mut result = num as i32;
			while result > magnitude / 10 {
				let digit = (result % magnitude) / (magnitude / 10);
				if digit == lh as i32 {
					result += diff * magnitude / 10;
				}
				magnitude *= 10;
			}
			return result as u32;
		},
		Operator::Octal => {
			return u32::from_str_radix(&format!("{:o}", num), 10).unwrap();
		},
		Operator::Backspace => {
			return num / 10;
		},
	}
}

pub fn part1(input: String) -> u32 {
	let operators = parse(input);
	let mut numbers = HashSet::new();
	numbers.insert(0);

	for _ in 0..3 {
		let mut new_numbers = HashSet::new();
		for number in numbers {
			new_numbers.insert(number);
			for operator in &operators {
				new_numbers.insert(apply(number, *operator));
			}
		}
		numbers = new_numbers;
	}

	numbers.iter().sum()
}

pub fn part2(input: String) -> u32 {
	let operators = parse(input);
	let mut numbers = HashSet::new();
	numbers.insert(0);

	loop {
		let mut new_numbers = HashSet::new();
		for number in &numbers {
			new_numbers.insert(*number);
			for operator in &operators {
				let result = apply(*number, *operator);
				if result <= 9999 {
					new_numbers.insert(result);
				}
			}
		}
		if numbers.len() == new_numbers.len() {
			break; //No new numbers inserted, so no new numbers are possible.
		}
		numbers = new_numbers;
	}

	numbers.iter().sum()
}