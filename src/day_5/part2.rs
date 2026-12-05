use std::collections::HashSet;

use crate::day_5::common::{Button, evaluate_sequence, parse_buttons};

pub fn part2(lines: &[String]) -> String {
  let current_buttons = parse_buttons(&lines[0]);
  let next_combinations: Vec<Vec<Button>> = current_buttons.iter().filter(|button| {
      match button {
        Button::Append(_) => true,
        Button::Replace(_, _) => true,
        _ => false,
      }
    }
  ).collect::<Vec<_>>().iter().map(|button| vec![**button]).collect();
  let mut reachable_numbers = HashSet::new();
  let mut next_numbers = vec![];
  let mut total_count = 0;
  for c in next_combinations.iter() {
    let count = evaluate_sequence(0, &c);
    reachable_numbers.insert(count);
    next_numbers.push(count);
    total_count += count;
  }
  while next_numbers.len() > 0 {
    let current_number: u32 = next_numbers.split_off(next_numbers.len() - 1)[0];
    for button in current_buttons.iter() {
      let count = evaluate_sequence(current_number, &vec![*button]);
      if count <= 9999 && !reachable_numbers.contains(&count) {
        reachable_numbers.insert(count);
        next_numbers.push(count);
        total_count += count;
      }
    }
  }
  total_count.to_string()
}
