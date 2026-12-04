use super::common::min_groups;

pub fn part2(lines: &[String]) -> String {
  let barcode = lines.join("");
  min_groups(&barcode).to_string()
}
