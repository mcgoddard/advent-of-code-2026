const CHARACTERS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn min_groups(line: &String) -> usize {
  let chars = line.chars().collect::<Vec<char>>();
  (1..=line.len()).find(|&p| {
    let mut groups = vec![None; p];
    chars.iter().enumerate().all(|(i, c)| {
      if !CHARACTERS.contains(c) {
        return true;
      }
      let group_index = i % p;
      if let Some(existing_char) = groups[group_index] {
        existing_char == c
      } else {
        groups[group_index] = Some(c);
        true
      }
    })
  }).expect("Failed to find a valid grouping for the line")
}
