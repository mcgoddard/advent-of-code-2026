use std::cmp::min;

const TREE: char = '#';

pub fn part1(_lines: &[String]) -> String {
  let mut found_squares = 0;
  for i in 0.._lines.len() {
    for j in 0.._lines[i].len() {
      if _lines[i].chars().nth(j).unwrap() == TREE {
        for k in 1..(min(_lines.len() - i, _lines[i].len() - j)) {
          if _lines[i + k].chars().nth(j).unwrap() == TREE &&
             _lines[i].chars().nth(j + k).unwrap() == TREE &&
             _lines[i + k].chars().nth(j + k).unwrap() == TREE {
            found_squares += 1;
          }
        }
      }
    }
  }
  found_squares.to_string()
}
