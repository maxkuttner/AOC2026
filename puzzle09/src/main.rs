use std::env;
use std::fs;

type Grid = Vec<Vec<char>>;


fn parse_grid(input: &str) -> Grid {
    let grid: Grid = input
        .lines()
        .map(|line| line.trim_end())
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    // every row must have the same width, or indexing later will go wrong
    if let Some(first) = grid.first() {
        for (r, row) in grid.iter().enumerate() {
            assert_eq!(row.len(), first.len(), "row {r} has a different width");
        }
    }
    grid
}

fn read_data() -> Grid {
    let mut path = env::current_dir().expect("path not found");
    path.push("data.txt");
    let input = fs::read_to_string(&path).expect("data.txt could not be read");
    parse_grid(&input)
}

fn print_grid(grid: &Grid) {
    for row in grid {
        println!("{}", row.iter().collect::<String>());
    }
}

// Direections: 
const N: u8 = 1;
const S: u8 = 2;
const W: u8 = 4;
const E: u8 = 8;
const DIRS: [u8; 4] = [N, S, W, E];

fn opposite(dir: u8) -> u8 {
    match dir {
        N => S,
        S => N,
        W => E,
        E => W,
        _ => unreachable!(),
    }
}

/// (drow, dcol) for one step in `dir`
fn step(dir: u8) -> (isize, isize) {
    match dir {
        N => (-1, 0),
        S => (1, 0),
        W => (0, -1),
        E => (0, 1),
        _ => unreachable!(),
    }
}

// every trace shape and the two directions it connects.
// exmaple: [F . #]  => (S | E) & opposite(W) =  S | E & E
const SHAPES: [(char, u8); 6] = [
    ('|', N | S),
    ('-', W | E),
    ('F', S | E),
    ('7', S | W),
    ('L', N | E),
    ('J', N | W),
];

// directions a tile connects, or None if it is not a trace ('#' or '.').
fn connections(ch: char) -> Option<u8> {
    SHAPES.iter().find(|&&(s, _)| s == ch).map(|&(_, dirs)| dirs)
}


fn candidates(grid: &Grid, r: usize, c: usize) -> Vec<char> {
    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;
    let mut must = 0u8; // directions that MUST connect
    let mut cant = 0u8; // directions that CAN'T connect

    // iterate over every neighbour N,O,S,W
    for dir in DIRS {
        let (dr, dc) = step(dir);
        let (nr, nc) = (r as isize + dr, c as isize + dc);

        // check for bounds of the grid
        if nr < 0 || nr >= rows || nc < 0 || nc >= cols {
            cant |= dir;
            continue;
        }

        let neighbour = grid[nr as usize][nc as usize];

        // 1) can't connect if there is an obstruction
        if neighbour == '#' { 
            cant |= dir; 
        } 
        // 2) check if there is something other than . and # ...
        else if let Some(theirs) = connections(neighbour) { 
            
            // if the neighbour is a connection ...
            if theirs & opposite(dir) != 0 { // check if teirs possible directions e.g. S | E match ours e.g. E => S | E & E = E != b0x
                // neighbour points at us -> we need to connect back
                must |= dir; 
            } else {
                cant |= dir; // neighbour faces away -> don't connect
            }
        }
    }

    // shapes that use every `must` direction and no `cant` direction
    SHAPES
        .iter()
        .filter(|&&(_, dirs)| dirs & must == must && dirs & cant == 0)
        .map(|&(shape, _)| shape)
        .collect()
}

fn deduce(grid: &mut Grid) {
    loop {
        let mut changed = false;
        for r in 0..grid.len() {
            for c in 0..grid[0].len() {
                if grid[r][c] != '.' {
                    continue; 
                }

                // place it only if exactly one shape fits
                if let [shape] = candidates(grid, r, c)[..] {
                    grid[r][c] = shape;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

// --- part 2: one closed loop through every tile -------------------------------

/// Same as `deduce`, but reports a dead end: Err if some '.' has no shape left.
/// Used after every guess in `solve_loop` to throw out wrong guesses early.
fn propagate(grid: &mut Grid) -> Result<(), ()> {
    loop {
        let mut changed = false;
        for r in 0..grid.len() {
            for c in 0..grid[0].len() {
                if grid[r][c] != '.' {
                    continue;
                }
                match candidates(grid, r, c)[..] {
                    [] => return Err(()), // nothing fits -> earlier guess was wrong
                    [shape] => {
                        grid[r][c] = shape;
                        changed = true;
                    }
                    _ => {} // still several options
                }
            }
        }
        if !changed {
            return Ok(());
        }
    }
}

/// True if the known traces already close a loop that does NOT cover every
/// non-'#' tile. Such a small loop can never become part of the single big
/// loop, so the current guesses are wrong.
fn has_small_loop(grid: &Grid) -> bool {
    let rows = grid.len();
    let cols = grid[0].len();
    let total = grid.iter().flatten().filter(|&&ch| ch != '#').count();
    let mut visited = vec![vec![false; cols]; rows];

    for sr in 0..rows {
        for sc in 0..cols {
            let Some(start_dirs) = connections(grid[sr][sc]) else { continue };
            if visited[sr][sc] {
                continue;
            }

            // walk along the trace from (sr, sc), always leaving through the
            // direction we did not come in from
            let (mut r, mut c) = (sr, sc);
            let mut came_from = 0u8;
            let mut dirs = start_dirs;
            let mut length = 0;
            loop {
                visited[r][c] = true;
                length += 1;

                let out = DIRS.into_iter().find(|&d| dirs & d != 0 && d != came_from).unwrap();
                let (dr, dc) = step(out);
                let (nr, nc) = (r as isize + dr, c as isize + dc);
                if nr < 0 || nc < 0 || nr as usize >= rows || nc as usize >= cols {
                    break; // points off the board: open end
                }
                let (nr, nc) = (nr as usize, nc as usize);

                if (nr, nc) == (sr, sc) {
                    // back at the start: a closed loop
                    if length < total {
                        return true;
                    }
                    break;
                }
                let Some(next_dirs) = connections(grid[nr][nc]) else { break }; // '.' ahead: open end
                if visited[nr][nc] {
                    break; // joins a path we already walked, which was open
                }
                r = nr;
                c = nc;
                came_from = opposite(out);
                dirs = next_dirs;
            }
        }
    }
    false
}

/// Part 2: fill every '.' so all traces form one closed loop.
/// Propagate forced shapes; if not done, guess the '.' with the fewest
/// options, try each option on a copy, and recurse (backtracking).
fn solve_loop(mut grid: Grid) -> Option<Grid> {
    if propagate(&mut grid).is_err() || has_small_loop(&grid) {
        return None;
    }

    // the '.' with the fewest options (fewest guesses to try)
    let mut best: Option<(usize, usize, Vec<char>)> = None;
    for r in 0..grid.len() {
        for c in 0..grid[0].len() {
            if grid[r][c] == '.' {
                let options = candidates(&grid, r, c);
                if best.as_ref().is_none_or(|(_, _, b)| options.len() < b.len()) {
                    best = Some((r, c, options));
                }
            }
        }
    }

    // no '.' left: every tile is a trace, all ends match, and no small loop
    // was found, so it is the single big loop
    let Some((r, c, options)) = best else {
        return Some(grid);
    };

    for shape in options {
        let mut attempt = grid.clone();
        attempt[r][c] = shape;
        if let Some(solved) = solve_loop(attempt) {
            return Some(solved);
        }
    }
    None
}

// --- scoring ------------------------------------------------------------------
fn base_time(ch: char) -> Option<u64> {
    match ch {
        '|' => Some(2),
        '-' => Some(3),
        'F' => Some(5),
        '7' => Some(7),
        'L' => Some(11),
        'J' => Some(13),
        _ => None, // '#' and undeduced '.' add nothing
    }
}

/// Sum of base time * (1 + row + 1000 * col) over every trace,
/// both the ones given in the input and the deduced ones.
fn score(grid: &Grid) -> u64 {
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if let Some(base) = base_time(ch) {
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}



fn solution01() {
    let mut grid = read_data();
    deduce(&mut grid);
    print_grid(&grid);
    println!("part 1 print time: {}", score(&grid));
}

fn solution02() {
    let grid = read_data();
    match solve_loop(grid) {
        Some(solved) => {
            print_grid(&solved);
            println!("part 2 print time: {}", score(&solved));
        }
        None => println!("part 2: no single loop possible"),
    }
}

fn main() {
    // solution01();
    solution02();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_example_1() {
        let input = "...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
        let grid = parse_grid(input);
        assert_eq!(grid.len(), 6);
        assert_eq!(grid[0].len(), 6);
        assert_eq!(grid[0][3], '#'); // row 0, col 3
        assert_eq!(grid[2][0], 'F');
        assert_eq!(grid[3][3], '7');
    }

    // the three examples from the puzzle page: solved grid and print time

    #[test]
    fn example_1() {
        let mut grid = parse_grid("...#..\n......\nF...F.\nL..7..\n......\n...#..\n");
        deduce(&mut grid);
        assert_eq!(
            grid,
            parse_grid("F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n")
        );
        assert_eq!(score(&grid), 290521);
    }

    #[test]
    fn example_2() {
        let mut grid = parse_grid("F-7\n|#|\nL-J\n");
        deduce(&mut grid);
        assert_eq!(score(&grid), 50104);
    }

    #[test]
    fn example_3() {
        let mut grid = parse_grid(
            "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n\
             .....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n",
        );
        deduce(&mut grid);
        assert_eq!(
            grid,
            parse_grid(
                "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\n\
                 F..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J\n",
            )
        );
        assert_eq!(score(&grid), 1853455);
    }

    // part 2 examples from the puzzle page

    #[test]
    fn example_1_part2() {
        let grid = parse_grid("...#..\n......\nF...F.\nL..7..\n......\n...#..\n");
        let solved = solve_loop(grid).expect("no loop found");
        assert_eq!(
            solved,
            parse_grid("F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ\n")
        );
        assert_eq!(score(&solved), 662985);
    }

    #[test]
    fn example_3_part2() {
        let grid = parse_grid(
            "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n\
             .....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n",
        );
        let solved = solve_loop(grid).expect("no loop found");
        assert_eq!(
            solved,
            parse_grid(
                "F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\n\
                 F--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J\n",
            )
        );
        assert_eq!(score(&solved), 2663193);
    }
}
