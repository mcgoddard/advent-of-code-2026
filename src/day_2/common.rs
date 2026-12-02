pub const CHARACTERS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn position_of(c: char) -> usize {
  CHARACTERS.iter().position(|&x| x == c).expect("unknown character")
}

pub fn distance_between_positions(to: usize, from: usize) -> usize {
  if from > to {
    from - to
  } else {
    CHARACTERS.len() - to + from
  }
}
