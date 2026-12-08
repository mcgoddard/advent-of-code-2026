pub fn parse_input(lines: &[String]) -> (String, usize, usize) {
  let seed = lines[0].split(": ").collect::<Vec<_>>()[1].to_string();
  let start = lines[1].split(": ").collect::<Vec<_>>()[1].parse::<usize>().expect("Invalid password start");
  let length = lines[2].split(": ").collect::<Vec<_>>()[1].parse::<usize>().expect("Invalid password length");
  (seed, start, length)
}
