use std::io;
use std::io::BufRead;

fn read_problem() -> (Vec<Vec<char>>, Vec<Vec<usize>>) {
  let mut grid: Vec<Vec<char>> = Vec::new();
  let mut corners: Vec<Vec<usize>> = Vec::new();

  let stdin = io::stdin();
  let mut lines = stdin.lock().lines();
  while let Some(Ok(line)) = lines.next() {
    let mut these_chars: Vec<char> = Vec::new();
    let mut these_corners: Vec<usize> = Vec::new();

    for (i, c) in line.char_indices() {
      these_chars.push(c);
      if c == '#' {
        these_corners.push(i);
      }
    }

    grid.push(these_chars);
    corners.push(these_corners);

    if grid.last().unwrap().len() != grid.first().unwrap().len() {
      panic!("invalid input: not a square")
    }
  }

  return (grid, corners);
}

fn main() {
  let (grid, corners) = read_problem();
  
  let mut count = 0;

  for (r1, these_corners) in corners.iter().enumerate() {
    for (i, ci) in these_corners.iter().enumerate() {
      for cj in these_corners.iter().skip(i + 1) {
        let width = cj - ci;
        let r2 = r1 + width; // should be square, so width should be height

        if r2 < grid.len() {
          if grid[r1][*ci] == '#' && grid[r1][*cj] == '#' && grid[r2][*ci] == '#' && grid[r2][*cj] == '#' {
            count += 1;
          }
        }
      }
    }
  }

  println!("{}", count);
}
