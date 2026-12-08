use crate::day_8::common::parse_input;

pub fn part1(lines: &[String]) -> String {
  let (mut s, start, length) = parse_input(lines);
  let mut n = 1;
  while s.len() < start + length {
    let new_segment: String = s[n-1..2*n-1].chars().rev().collect();
    s = format!("{}{}", s, new_segment);
    n += 1;
  }
  s[start-1..(start+length-1)].to_string()
}
