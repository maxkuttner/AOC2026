use std::collections::HashSet;
use std::fs::{File, read};
use std::io::{BufRead, BufReader};
use std::{env, print, println};


// read file line for line
fn read_file() -> Vec<Vec<bool>> {
    let mut path = env::current_dir().expect("path not found");
    path.push("./data.txt");
    let file = File::open(path).expect("file could not be opened");
    let buf_reader = BufReader::new(file);
    let mut grid: Vec<Vec<bool>> = Vec::new();
    for line in buf_reader.lines() {
        let line = line.expect("line could not be read");
        grid.push(line.chars().map(|c| c == '#').collect());
    }
    grid
}


fn count_squares(i: usize, j: usize, grid: &Vec<Vec<bool>>) -> u32 {
    let mut k: usize = 1;
    let mut count: u32 = 0;
    while i + k < grid.len() && j+k < grid.len(){
        if grid[i+k][j] && grid[i][j+k] && grid[i+k][j+k] {
            println!("found one at {}, {}", i+k, j+k);
            count += 1;
        }
        k += 1;
    }
    count
}



// for each element in grid until m-2, n-2 
//      -> expand down and right until you reach the end 
//      -> you find a square record it
// -----------------------------------------------------
fn solution01(){
    let grid = read_file();
    let n = grid.len(); // we assume that it is a nxn grid
    let mut count: u32 = 0;
    for i in 0..(n-1) {
        for j in 0..(n-1) {
            if !grid[i][j] {continue;}
            let c = count_squares(i, j, &grid);
            println!("found {c} squares starting from {i} {j}");
            count += c;
        }
    }
    println!("total squares: {count}");
}


type Vertex = (i32, i32);

#[derive(Debug, PartialEq, Eq, Hash)]
struct Square {
    vertices: [Vertex; 4]
}

impl Square {
    fn new(mut vertices: [Vertex; 4]) -> Square {
        // sort array 
        vertices.sort();
        Square { vertices }
    }
}



fn count_squares2(
    x: Vertex, 
    y: Vertex, 
    seen: &mut HashSet<Square>, 
    n: &i32, 
    positions: &[Vertex]
) -> u32 {
    // find all possible squarees for a ----> b
    let (dx, dy) = (y.0 - x.0, y.1 - x.1);
    let directions: [(i32, i32); 2] = [(-dy, dx), (dy, -dx)]; 
    let mut count: u32 = 0;
    for dir in directions {
        let w: Vertex = (x.0 + dir.0, x.1 + dir.1);
        let z: Vertex = (y.0 + dir.0, y.1 + dir.1);
        let vertices = [w, x, y, z];
        // check if in-bounds
        if !vertices.iter().all(|(vx, vy)| vx >= &0 && vx < n && vy >= &0 && vy < n) {
            continue;
        }
        if !vertices.iter().all(|v| positions.contains(v)) {
            continue;
        }

        let square = Square::new(vertices);
        if !seen.contains(&square) {
            count += 1;
            seen.insert(square);
        }
    }
    count
}


fn solution02() {
    let grid = read_file();
    let n = grid.len(); // we assume that it is a nxn grid
    let ni = n as i32;
    let mut positions: Vec<Vertex> = Vec::new();
    for i in 0..n {
        for j in 0..n {
            if !grid[i][j] {continue;}
            positions.push((i as i32, j as i32));
        }
    }

    let mut count: u32 = 0;
    // collect squares we have already seen
    let mut seen: HashSet<Square> = HashSet::new();
    for x in &positions {
        for y in &positions {
            if x == y {continue;}
            count += count_squares2(*x, *y, &mut seen, &ni, &positions);
        }
    }

    println!("total squares: {count}");
}

fn main() {
    // solution01();
    // let x = Square::new([(1,2), (1,1), (2,2), (3,3)]);
    // let y = Square::new([(1,1), (1,2), (2,2), (3,3)]);
    // println!("is it truee: {}", x == y);
    solution02();
}

// let grid = read_file();
// for i in 0..grid.len(){
//     for j in 0..grid.len() {
//         print!("{} ", grid[i][j]);
//     }
//     println!();
// }