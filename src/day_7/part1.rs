use std::collections::HashMap;

use super::common::{ Instruction, Point, parse_instruction };

const TARGET: &'static str  = "SHOVEL";

fn walk_instructions<'a>(i: &Instruction, instructions: &HashMap<String, Instruction>) -> Point {
  return match i {
    Instruction::IsAt(p) => p.clone(),
    Instruction::IsBetween(a, b) => {
      let pa = walk_instructions(instructions.get(a).unwrap(), instructions);
      let pb = walk_instructions(instructions.get(b).unwrap(), instructions);
      return Point { x: (pa.x + pb.x) / 2, y: (pa.y + pb.y) / 2 };
    }
    Instruction::IsFrom(p, a) => {
      let pa = walk_instructions(instructions.get(a).unwrap(), instructions);
      return Point { x: (pa.x + p.x), y: (pa.y + p.y) };
    }
  }
}

pub fn part1(lines: &[String]) -> String {
  let mut instructions = HashMap::new();
  lines.iter().map(|l| parse_instruction(l)).for_each(|(k, v)| { instructions.insert(k, v); });
  let target_instruction = instructions.get(TARGET).expect("No start point found!");
  let result = walk_instructions(&target_instruction, &instructions);
  result.to_string()
}
