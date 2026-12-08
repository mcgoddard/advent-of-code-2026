use crate::day_8::common::parse_input;

pub fn part2(lines: &[String]) -> String {
  let (s, mut start, length) = parse_input(lines);
  start += 10_usize.pow(14);
  (start-1..(start+length-1)).map(|p| find_character(p as u64, &s)).collect::<String>()
}

fn find_character(position: u64, seed: &String) -> char {
  let mut p = position;
  let seed_length = seed.len() as u64;
  // Read the triangle numbers down to find the starting position
  while p >= seed_length {
    // Index of p within the appended part of the string
    let q = p - seed_length;
    // Solve the quadratic for q >= m(m+1)/2 to give the number of COMPLETE blocks before q
    let m = (u64::isqrt((8 * q) + 1) - 1) / 2;
    // Offset of p within the block appended on step m + 1
    let j = q - (m * (m + 1)) / 2;
    // That block is s[m..=2m] reversed, so offset j came from s[2m - j]
    p = 2 * (m + 1) - 2 - j;
  }
  seed.chars().nth(p as usize).unwrap()
}
