use std::collections::HashMap;

pub fn part2(lines: &[String]) -> String {
  let counts = lines.iter().fold(HashMap::new(), |mut map, line| {
    let int_value = line.parse::<i32>().unwrap();
    *map.entry(int_value).or_insert(0) += 1;
    map
  });
  let mut count_pairs: Vec<(&i32, &i32)> = counts.iter().collect();
  count_pairs.sort_by(|a, b| b.1.cmp(a.1).reverse());
  (count_pairs[0].0 * count_pairs[1].0 * count_pairs[2].0).to_string()
}
