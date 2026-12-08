use std::collections::HashMap;

use z3::{Solver, ast::{Int, Real}};

use super::common::{ Instruction, parse_instruction };

pub fn part2(lines: &[String]) -> String {
  let instructions: Vec<_, _> = lines.iter().map(parse_instruction).collect();
  // Generate the constants, including those that are never on the left hand side
  let mut constants: HashMap<_, _> = HashMap::new();
  instructions.iter().for_each(|(k, i)| {
    constants.entry(k).or_insert(Real::fresh_const(k));
    match i {
      Instruction::IsBetween(p1, p2) => {
        constants.entry(p1).or_insert(Real::fresh_const(p1));
        constants.entry(p2).or_insert(Real::fresh_const(p2));
      },
      Instruction::IsFrom(_, p1) => {
        constants.entry(p1).or_insert(Real::fresh_const(p1));
      },
      _ => {}
    }
  });
  let x_solution = solve(&instructions, &constants, 0);
  let y_solution = solve(&instructions, &constants, 1);
  format!("{},{}", x_solution, y_solution)
}

fn solve(instructions: &Vec<(String, Instruction)>, constants: &HashMap<&String, Real>, index: usize) -> i64 {
  // The faffing with Real below is because some of the Between commands resolve to non-integer values and I CBA trying to resolve only the relevant instructions
  let solver = Solver::new();
  for (s, instruction) in instructions {
    match instruction {
      Instruction::IsAt(p) => { solver.assert(&constants[&s].eq(Real::from_int(&Int::from_i64(p[index])))); },
      Instruction::IsBetween(o1, o2) => { solver.assert((&constants[&s] * Real::from_int(&Int::from_i64(2))).eq(&constants[&o1] + &constants[&o2])) },
      Instruction::IsFrom(p, o) => { solver.assert((&constants[&s]).eq(&constants[&o] + Real::from_int(&Int::from_i64(p[index])))) }
    }
  }
  let solution = solver.check_and_get_model(&constants[&"X".to_string()], false).expect("No solution found for x coordinate!");
  to_int(solution)
}

fn to_int(r: Real) -> i64 {
  match r.as_rational() {
    Some((n, 1)) => n,
    other => panic!("Expected an integer coordinate, got {:?}", other),
  }
}
