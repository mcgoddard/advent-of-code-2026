use std::collections::{HashMap, HashSet, VecDeque};

use crate::day_6::common::parse_input;

pub fn part2(lines: &[String]) -> String {
  let links = parse_input(lines);
  // Breadth first search
  let corners = links.iter().filter(|(_, v)| v.len() == 2).map(|(k, _)| *k);
  let mut steps: HashMap<&str, Vec<i32>> = HashMap::new();
  let mut seen = vec![HashSet::new(); 4];
  let mut queue: VecDeque<(&str, usize, i32)> = VecDeque::new();
  for (i, c) in corners.enumerate() {
    queue.push_back((c, i, 0));
    seen[i].insert(c);
  }
  while let Some((position, start_index, s)) = queue.pop_front() {
    steps.entry(position).or_insert_with(|| vec![0; 4])[start_index] = s;
    for n in &links[position] {
      if seen[start_index].insert(*n) {
        queue.push_back((*n, start_index, s + 1));
      }
    }
  }
  // Resolve corners
  // let known_points = [(11,20), (10,22), (12,20)]; SAMPLE
  let known_points = [(47,30), (29,59), (56,35)];
  let mut corner_candidates: HashMap<(i32, i32), usize> = HashMap::default();
  for i in 0..4 {
    let mut counts: HashMap<(i32, i32), usize> = HashMap::new();
    for (point_index, point) in known_points.iter().enumerate() {
      let distance = steps[&(point_index + 1).to_string()[..]][i] as i32;
      let top = point.1 - distance;
      let bottom = point.1 + distance;
      for x in point.0 - distance..=point.0 + distance {
        let dx = point.0.abs_diff(x) as i32;
        let y1 = top + dx;
        let y2 = bottom - dx;
        *counts.entry((x, y1)).or_default() += 1;
        if y1 != y2 {
          *counts.entry((x, y2)).or_default() += 1;
        }
      }
    }
    corner_candidates.extend(counts.into_iter().filter(|(_, c)| *c == 3).map(|(c, _)| (c, i)));
  }
  let side_length = links.len().isqrt() as i32;
  let mut corner_coordinates = [(0, 0); 4];
  for (&candidate_coordinate, &candidate_index) in &corner_candidates {
    if let Some(top_right) = corner_candidates.get(&(candidate_coordinate.0 + side_length - 1, candidate_coordinate.1)) &&
      let Some(bottom_left) = corner_candidates.get(&(candidate_coordinate.0, candidate_coordinate.1 + side_length - 1)) &&
      let Some(bottom_right) = corner_candidates.get(&(candidate_coordinate.0 + side_length - 1, candidate_coordinate.1 + side_length - 1)) {
        corner_coordinates[candidate_index] = candidate_coordinate;
        corner_coordinates[*top_right] = (candidate_coordinate.0 + side_length - 1, candidate_coordinate.1);
        corner_coordinates[*bottom_left] = (candidate_coordinate.0, candidate_coordinate.1 + side_length - 1);
        corner_coordinates[*bottom_right] = (candidate_coordinate.0 + side_length - 1, candidate_coordinate.1 + side_length - 1);
      }
  }
  // Get bounds
  let min_x = corner_coordinates.iter().map(|c| c.0).min().unwrap();
  let max_x = corner_coordinates.iter().map(|c| c.0).max().unwrap();
  let min_y = corner_coordinates.iter().map(|c| c.1).min().unwrap();
  let max_y = corner_coordinates.iter().map(|c| c.1).max().unwrap();
  // Resolve position of light 2026
  // let steps_2026 = &steps[&"7"] SAMPLE;
  let steps_2026 = &steps[&"2026"];
  for x in min_x..=max_x {
    for y in min_y..=max_y {
      if (0..4).all(|i| steps_2026[i] as u32 == corner_coordinates[i].0.abs_diff(x) + corner_coordinates[i].1.abs_diff(y)) {
        return format!("{x},{y}").to_string();
      }
    }
  }
  panic!("No solution found!")
}
