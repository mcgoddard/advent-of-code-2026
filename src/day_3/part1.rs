use std::cmp::min;

const TREE: char = '#';

pub fn part1(lines: &[String]) -> String {
  let mut found_squares = 0;
  for i in 0..lines.len() {
    for j in 0..lines[i].len() {
      if lines[i].chars().nth(j).unwrap() == TREE {
        for k in 1..(min(lines.len() - i, lines[i].len() - j)) {
          if lines[i + k].chars().nth(j).unwrap() == TREE &&
             lines[i].chars().nth(j + k).unwrap() == TREE &&
             lines[i + k].chars().nth(j + k).unwrap() == TREE {
            found_squares += 1;
          }
        }
      }
    }
  }
  found_squares.to_string()
}
