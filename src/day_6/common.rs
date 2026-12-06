use std::collections::{HashMap, HashSet};

pub fn parse_input(lines: &[String]) -> HashMap<&str, HashSet<&str>> {
  let mut links: HashMap<&str, HashSet<&str>> = HashMap::new();
  for line in lines {
    let parts: Vec<&str> = line.split("-").collect();
    let k = parts[0];
    let vs: HashSet<&str> = parts[1].split(",").collect();
    links.entry(k).and_modify(|v| v.extend(vs.clone())).or_insert(vs.clone());
    for v in vs {
      links.entry(v).and_modify(|ov| ov.extend(vec![k])).or_insert(HashSet::from([k]));
    }
  }
  links
}
