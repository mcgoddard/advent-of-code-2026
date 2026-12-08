use std::{fmt, ops::Index};

#[derive(Debug, Clone)]
pub struct Point {
  pub x: i64,
  pub y: i64,
}

impl Index<usize> for Point {
    type Output = i64;

    fn index(&self, i: usize) -> &Self::Output {
        match i {
            0 => &self.x,
            1 => &self.y,
            _ => panic!("Point index out of range"),
        }
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
      write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Debug, Clone)]
pub enum Instruction {
  IsAt(Point),
  IsFrom(Point, String),
  IsBetween(String, String),
}

pub fn parse_instruction(line: &String) -> (String, Instruction) {
  let parts: Vec<&str> = line.split_whitespace().collect();
  if line.contains("is between") {
    return (parts[0].to_string(), Instruction::IsBetween(parts[3].to_string(), parts[5].to_string()));
  } else if line.contains("is at") {
    let point_parts: Vec<&str> = parts[3].split(",").collect();
    return (parts[0].to_string(), Instruction::IsAt(Point { x: point_parts[0].parse::<i64>().unwrap(), y: point_parts[1].parse::<i64>().unwrap() }));
  } else {
    let point_parts: Vec<&str> = parts[2].split(",").collect();
    let point = Point { x: point_parts[0].parse::<i64>().unwrap(), y: point_parts[1].parse::<i64>().unwrap() };
    return (parts[0].to_string(), Instruction::IsFrom(point, parts[4].to_string()));
  }
}
