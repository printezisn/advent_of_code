pub fn run() {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let mut total_distance = 0_u64;
  let mut current_index = 0_u8;

  for color in input.chars() {
    let next: u8 = match color {
      'r' => 0,
      'o' => 1,
      'y' => 2,
      'g' => 3,
      'b' => 4,
      'v' => 5,
      _ => panic!("Invalid color: {color}")
    };

    if current_index >= next {
      total_distance += u64::from(6 - current_index + next);
    } else {
      total_distance += u64::from(next - current_index);
    }

    current_index = next;
  }

  println!("{total_distance}");
}