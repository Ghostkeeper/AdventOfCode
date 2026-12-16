fn parse(input: String) -> Vec<Box<dyn Fn(i64) -> i64>> {
	let mut instructions: Vec<Box<dyn Fn(i64) -> i64>> = vec!();
	for line in input.split("\n") {
		let mut instruction = line.to_owned();
		let mut condition = String::new();

		let if_split = line.split_once(" if ");
		if if_split.is_some() {
			instruction = if_split.unwrap().0.to_owned();
			condition = if_split.unwrap().1.to_owned();
		}
		if instruction.contains("acc + ") {
			let operand = instruction[12..].parse::<i64>().unwrap();
			if condition == "" {
				instructions.push(Box::new(move |acc| acc + operand));
			} else if condition.contains("acc < ") {
				let condition_operand = condition[6..].parse::<i64>().unwrap();
				instructions.push(Box::new(move |acc| if acc < condition_operand { acc + operand } else { acc }));
			} else if condition.contains("acc > ") {
				let condition_operand = condition[6..].parse::<i64>().unwrap();
				instructions.push(Box::new(move |acc| if acc > condition_operand { acc + operand } else { acc }));
			} else {
				panic!("Unknown condition: {}", condition);
			}
		} else if instruction.contains(" - acc") {
			let operand = instruction[6..instruction.len() - 6].parse::<i64>().unwrap();
			if condition == "" {
				instructions.push(Box::new(move |acc| operand - acc));
			} else if condition.contains("acc < ") {
				let condition_operand = condition[6..].parse::<i64>().unwrap();
				instructions.push(Box::new(move |acc| if acc < condition_operand { operand - acc } else { acc }));
			} else if condition.contains("acc > ") {
				let condition_operand = condition[6..].parse::<i64>().unwrap();
				instructions.push(Box::new(move |acc| if acc > condition_operand { operand - acc } else { acc }));
			} else {
				panic!("Unknown condition: {}", condition);
			}
		} else {
			panic!("Unknown instruction: {}", instruction);
		}
	}

	instructions
}

pub fn part1(input: String) -> i64 {
	let instructions = parse(input);

	let mut value = 2026;
	for instruction in instructions {
		value = instruction(value);
	}

	value
}