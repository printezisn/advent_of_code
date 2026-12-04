fn are_dependencies_satisfied(s: &mut Vec<char>, dependencies: &Vec<(usize, usize)>) -> bool {
  let mut has_changes = true;

  while has_changes {
    has_changes = false;

    for dependency in dependencies.iter() {
      let (a, b) = dependency;

      if s[*a] == '?' && s[*b] == '?' {
        continue;
      }
      if s[*a] == '?' {
        s[*a] = s[*b];
        has_changes = true;
        continue;
      }
      if s[*b] == '?' {
        s[*b] = s[*a];
        has_changes = true;
        continue;
      }
      if s[*a] != s[*b] {
        return false;
      }
    }
  }

  true
}

fn find_barcode_min_instructions(s: &str) -> usize {
  let len = s.len();
  let s = s.chars().collect::<Vec<char>>();

  for window in 1..len {
    let mut left = 0_usize;
    let mut right = window;
    let mut dependencies = Vec::<(usize, usize)>::new();

    while right < len {
      if s[left] == '?' || s[right] == '?' {
        dependencies.push((left, right));
      } else if s[left] != s[right] {
        break;
      }

      left += 1;
      right += 1;
    }

    if right >= len && are_dependencies_satisfied(&mut s.clone(), &dependencies) {
      return window;
    }
  }

  len
}

pub fn run(strip_newlines: bool) {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let sanitized_input: String;
  let lines = if strip_newlines {
    sanitized_input = input.chars().filter(|s| !s.is_whitespace()).collect::<String>();
    vec![sanitized_input.as_str()]
  } else {
    input.split_whitespace().collect::<Vec<&str>>()
  };
  let mut result = 0_usize;

  for barcode in lines {
    result += find_barcode_min_instructions(barcode);
  }

  println!("{result}");
}