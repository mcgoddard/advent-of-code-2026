use std::{cmp::min, collections::HashSet};

const TREE: char = '#';

pub fn part2(_lines: &[String]) -> String {
  let grid = _lines.iter().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();
  let mut found_squares = HashSet::new();
  for y1 in 0..grid.len() {
    for x1 in 0..grid[y1].len() {
      if grid[y1][x1] == TREE {
        for dy in 0..(min(grid.len() - y1, grid[y1].len() - x1)) {
          for dx in 0..(min(grid.len() - y1, grid[y1].len() - x1)) {
            if dy == 0 && dx == 0 {
              continue;
            }
            let x2 = x1 + dx;
            let y2 = y1 + dy;
            if grid[y2][x2] == TREE {
              if x2 >= dy && x1 >= dy && y2 + dx < grid.len() && y1 + dx < grid.len() {
                let case_1_c_x = x2 - dy;
                let case_1_c_y = y2 + dx;
                let case_1_d_x = x1 - dy;
                let case_1_d_y = y1 + dx;
                if grid[case_1_c_y][case_1_c_x] == TREE &&
                  grid[case_1_d_y][case_1_d_x] == TREE {
                  let mut square = vec![(x1, y1), (x2, y2), (case_1_c_x, case_1_c_y), (case_1_d_x, case_1_d_y)];
                  square.sort_unstable_by_key(|item| (item.0, item.1));
                  found_squares.insert(square);
                }
              }
              if y2 >= dx && y1 >= dx && x2 + dy < grid[y1].len() && x1 + dy < grid[y1].len() {
                let case_2_c_x = x2 + dy;
                let case_2_c_y = y2 - dx;
                let case_2_d_x = x1 + dy;
                let case_2_d_y = y1 - dx;
                if grid[case_2_c_y][case_2_c_x] == TREE &&
                  grid[case_2_d_y][case_2_d_x] == TREE {
                  let mut square = vec![(x1, y1), (x2, y2), (case_2_c_x, case_2_c_y), (case_2_d_x, case_2_d_y)];
                  square.sort_unstable_by_key(|item| (item.0, item.1));
                  found_squares.insert(square);
                }
              }
              let midpoint = ((x1 + x2) / 2, (y1 + y2) / 2);
              if dy % 2 == 0 && dx % 2 == 0 && midpoint.0 < grid[y1].len() && midpoint.1 < grid.len() && midpoint.0 >= (dy / 2) && midpoint.1 >= (dx / 2) {
                let case_3_c_x = midpoint.0 - (dy / 2);
                let case_3_c_y = midpoint.1 + (dx / 2);
                let case_3_d_x = midpoint.0 + (dy / 2);
                let case_3_d_y = midpoint.1 - (dx / 2);
                if grid[case_3_c_y][case_3_c_x] == TREE &&
                  grid[case_3_d_y][case_3_d_x] == TREE {
                  let mut square = vec![(x1, y1), (x2, y2), (case_3_c_x, case_3_c_y), (case_3_d_x, case_3_d_y)];
                  square.sort_unstable_by_key(|item| (item.0, item.1));
                  found_squares.insert(square);
                }
              }
            }
          }
        }
      }
    }
  }
  found_squares.len().to_string()
}
