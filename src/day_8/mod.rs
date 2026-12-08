use advent_of_code_2026::SolverTrait;

mod common;
mod part1;
mod part2;

pub struct Solver;

impl SolverTrait for Solver {
  fn part_1(&self, lines: &[String]) -> String {
    part1::part1(lines)
  }

  fn part_2(&self, lines: &[String]) -> String {
    part2::part2(lines)
  }
}
