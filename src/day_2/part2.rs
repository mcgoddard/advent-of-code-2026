use std::collections::HashSet;
use std::iter::repeat_n;

use super::common::{position_of, CHARACTERS, distance_between_positions};
use super::part1::part1;

pub fn part2(lines: &[String]) -> String {
  let program = lines[0].chars();
  let letter_count = program.fold([0usize; CHARACTERS.len()], |mut acc, c| {
    let index = position_of(c);
    acc[index] += 1;
    acc
  });
  let mut last_position = 0;
  let mut new_program = Vec::new();
  let mut used_characters = HashSet::new();
  for _ in 0..letter_count.len() {
    let mut max_travelled = 0;
    let mut current_position = 0;
    for c in CHARACTERS.iter().filter(|&&c| !used_characters.contains(&c)) {
      let potential_position = position_of(*c);
      let travelled = distance_between_positions(potential_position, last_position);
      if travelled > max_travelled {
        max_travelled = travelled;
        current_position = potential_position;
      }
    }
    new_program.extend(repeat_n(CHARACTERS[current_position], letter_count[current_position]));
    used_characters.insert(CHARACTERS[current_position]);
    last_position = current_position;
  }
  part1(&[new_program.iter().collect::<String>()])
}
