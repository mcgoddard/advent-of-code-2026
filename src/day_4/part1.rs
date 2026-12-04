use super::common::min_groups;

pub fn part1(lines: &[String]) -> String {
  let mut total_instructions = 0;
  for line in lines {
    total_instructions += min_groups(line);
  }
  total_instructions.to_string()
}
