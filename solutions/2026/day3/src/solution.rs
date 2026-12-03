pub fn run(no_rotation: bool) {
  let input = std::fs::read_to_string("input.txt").unwrap();
  let lines = input.split_whitespace().collect::<Vec<&str>>();
  let mut trees_set = std::collections::HashSet::<(isize, isize)>::new();
  let mut trees_arr = Vec::<(isize, isize)>::new();
  let mut total_squares = 0_usize;

  for (i, line) in lines.iter().enumerate() {
    for (j, ch) in line.chars().enumerate() {
      if ch == '#' {
        trees_set.insert((i as isize, j as isize));
        trees_arr.push((i as isize, j as isize));
      }
    }
  }

  for i in 0..trees_arr.len() {
    for j in i + 1..trees_arr.len() {
      let (ax, ay) = trees_arr[i];
      let (bx, by) = trees_arr[j];
      let dx = ay - by;
      let dy = bx - ax;

      if no_rotation && dy != 0 {
        continue;
      }
      
      if trees_set.contains(&(ax + dx, ay + dy)) && trees_set.contains(&(bx + dx, by + dy)) {
        total_squares += 1;
      }
      if trees_set.contains(&(ax - dx, ay - dy)) && trees_set.contains(&(bx - dx, by - dy)) {
        total_squares += 1;
      }
    }
  }

  println!("{}", if no_rotation { total_squares / 2 } else { total_squares / 4 });
}