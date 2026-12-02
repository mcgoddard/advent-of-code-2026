use super::common::{position_of, distance_between_positions};

pub fn part1(lines: &[String]) -> String {
  let mut current_position = 0;
  let mut last_position;
  let mut total_distance = 0;
  for c in lines[0].chars() {
    last_position = current_position;
    current_position = position_of(c);
    total_distance += distance_between_positions(current_position, last_position);
  }
  total_distance.to_string()
}
