use std::{collections::HashSet, vec};

use crate::day_5::common::{Button, evaluate_sequence, parse_buttons};

pub fn part1(lines: &[String]) -> String {
  let current_buttons = parse_buttons(&lines[0]);
  let button_presses = 3;
  let mut combinations: Vec<Vec<Button>> = current_buttons.iter().filter(|button| {
      match button {
        Button::Append(_) => true,
        Button::Replace(_, _) => true,
        _ => false,
      }
    }
  ).collect::<Vec<_>>().iter().map(|button| vec![**button]).collect();
  let mut next_combinations = combinations.clone();
  for _ in 1..button_presses {
    next_combinations = next_combinations.iter().map(|combination: &Vec<Button>| {
      current_buttons.iter().map(move |button| {
        let mut new_combination = combination.clone();
        new_combination.push(button.clone());
        new_combination
      }).collect::<Vec<_>>()
    }).flatten().collect::<Vec<_>>();
    combinations.extend(next_combinations.clone());
  }
  let mut reachable_numbers = HashSet::new();
  for combination in combinations {
    reachable_numbers.insert(evaluate_sequence(0, &combination));
  }
  let total_count: u32 = reachable_numbers.iter().sum();
  total_count.to_string()
}
