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
  // The faffing with Real below is because some of the Between commands resolve to non-integer values and I CBA trying to resolve only the relevant instructions
  let x_solver = Solver::new();
  for (s, instruction) in instructions.clone() {
    match instruction {
      Instruction::IsAt(p) => { x_solver.assert(&constants[&s].eq(Real::from_int(&Int::from_i64(p.x as i64)))); },
      Instruction::IsBetween(o1, o2) => { x_solver.assert((&constants[&s] * Real::from_int(&Int::from_i64(2))).eq(&constants[&o1] + &constants[&o2])) },
      Instruction::IsFrom(p, o) => { x_solver.assert((&constants[&s]).eq(&constants[&o] + Real::from_int(&Int::from_i64(p.x as i64)))) }
    }
  }
  let x_solution = x_solver.check_and_get_model(&constants[&"X".to_string()], false).expect("No solution found for x coordinate!");
  let y_solver = Solver::new();
  for (s, instruction) in instructions.clone() {
    match instruction {
      Instruction::IsAt(p) => { y_solver.assert(&constants[&s].eq(Real::from_int(&Int::from_i64(p.y as i64)))); },
      Instruction::IsBetween(o1, o2) => { y_solver.assert((&constants[&s] * Real::from_int(&Int::from_i64(2))).eq(&constants[&o1] + &constants[&o2])) },
      Instruction::IsFrom(p, o) => { y_solver.assert((&constants[&s]).eq(&constants[&o] + Real::from_int(&Int::from_i64(p.y as i64)))) }
    }
  }
  let y_solution = y_solver.check_and_get_model(&constants[&"X".to_string()], false).expect("No solution found for y coordinate (although this shouldn't happen because we found x ok)!");
  let to_int = |r: Real| match r.as_rational() {
    Some((n, 1)) => n,
    other => panic!("Expected an integer coordinate, got {:?}", other),
  };
  format!("{},{}", to_int(x_solution), to_int(y_solution))
}
