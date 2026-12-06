use super::common::parse_input;

pub fn part1(lines: &[String]) -> String {
  let mut links = parse_input(lines);
  while links.len() > 1 {
    let edge_nodes: Vec<&str> = links.iter().filter(|(_, v)| v.len() < 4).map(|(k, _)| *k).collect();
    for k in edge_nodes {
      links.remove(k);
      for lv in links.values_mut() {
        lv.remove(k);
      }
    }
  }
  links.keys().collect::<Vec<&&str>>()[0].to_string()
}
