fn color_order(color: char) -> u8 {
  match color {
    'r' => 0,
    'v' => 1,
    'b' => 2,
    'g' => 3,
    'y' => 4,
    'o' => 5,
    _ => panic!("Invalid color: {color}")
  }
}

fn color_index(color: char) -> u8 {
  match color {
    'r' => 0,
    'o' => 1,
    'y' => 2,
    'g' => 3,
    'b' => 4,
    'v' => 5,
    _ => panic!("Invalid color: {color}")
  }
}

pub fn run() {
  let mut input = std::fs::read_to_string("input.txt").unwrap().chars().collect::<Vec<char>>();
  input.sort_by(|a, b| color_order(*a).cmp(&color_order(*b)));

  let mut total_distance = 0_u64;
  let mut current_index = 0_u8;

  for color in input {
    let next = color_index(color);

    if current_index >= next {
      total_distance += u64::from(6 - current_index + next);
    } else {
      total_distance += u64::from(next - current_index);
    }

    current_index = next;
  }

  println!("{total_distance}");
}