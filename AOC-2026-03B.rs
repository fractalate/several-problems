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

// either the left edge of upper left edge of a square
// p1 is the upper point on the edge
// p2 is the lower point on the edge
// p2 is horizontally aligned or to the left of p1
//
//   #      <---- p1
//
//      ?
// #        <---- p2
//
//    ?
fn is_left_edge_of_square(grid: &Vec<Vec<char>>, p1: (usize, usize), p2: (usize, usize)) -> bool {
  let delta_rows = p2.0 - p1.0;
  let delta_cols = p1.1 - p2.1;

  let p3 = (p1.0 + delta_cols, p1.1 + delta_rows);
  let p4 = (p2.0 + delta_cols, p2.1 + delta_rows);

  if p3.0 >= grid.len() || p3.1 >= grid[0].len() {
    return false;
  }

  if p4.0 >= grid.len() || p4.1 >= grid[0].len() {
    return false;
  }

  return grid[p3.0][p3.1] == '#' && grid[p4.0][p4.1] == '#';
}

fn main() {
  let (grid, corners) = read_problem();
  
  let mut count = 0;

  for (r1, r1_corners) in corners.iter().enumerate() {
    for c1 in r1_corners.iter() {
      for (r2, r2_corners) in corners.iter().enumerate().skip(r1 + 1) {
        for c2 in r2_corners.iter() {
          // r2 > r1 by loop structure and we want c2 <= c1
          // so that we have a vertical or positive slope segment
          if c2 > c1 {
            break;
          }

          if is_left_edge_of_square(&grid, (r1, *c1), (r2, *c2)) {
            count += 1;
          }
        }
      }
    }
  }

  println!("{}", count);
}
