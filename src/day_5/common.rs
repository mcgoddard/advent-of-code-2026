#[derive(Debug, Clone, Copy)]
pub enum Button {
  Append(u32),
  Multiply(u32),
  Divide(u32),
  Replace(u32, u32),
  Octal,
  Backspace,
}

pub fn evaluate_sequence(start: u32, combination: &Vec<Button>) -> u32 {
  let mut count = start;
  for button_press in combination {
    match button_press {
      Button::Append(v) => { count = count * 10 + v; },
      Button::Multiply(v) => { count = count * v; },
      Button::Divide(v) => { count = count / v; },
      Button::Replace(v1, v2) => { count = count.to_string().replace(&v1.to_string(), &v2.to_string()).parse::<u32>().unwrap(); },
      Button::Octal => { count = format!("{count:o}").parse::<u32>().unwrap() },
      Button::Backspace => { count = count / 10; }
    }
  }
  count
}

pub fn parse_buttons(line: &String) -> Vec<Button> {
  let buttons_text = line.split_whitespace();
  buttons_text.into_iter().map(|button_text| {
    let trimmed = button_text.replace("[", "").replace("]", "");
    match trimmed.as_str() {
      "oct" => Button::Octal,
      "bksp" => Button::Backspace,
      _ => {
        let chars = trimmed.chars().collect::<Vec<char>>();
        match chars[0] {
          '*' => Button::Multiply(chars[1].to_digit(10).unwrap()),
          '/' => Button::Divide(chars[1].to_digit(10).unwrap()),
          _ => {
            if chars.len() == 1 {
              Button::Append(chars[0].to_digit(10).unwrap())
            } else {
              Button::Replace(chars[0].to_digit(10).unwrap(), chars[3].to_digit(10 ).unwrap())
            }
          },
        }
      }
    }
  }).collect()
}
