use std::collections::HashMap;
// the way is repeated ssequencee 'roygbv'
// i.e. roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...

use std::{env};
use std::{fs, println};

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];



// take the current position and next position
// => calculate and update the amount of moves
fn move_next(current: char, next: char, moves: &mut usize) -> char{
    let current_idx = WAYPOINTS.iter().position(|&w| w == current)
        .expect("invalid current char") as i32;
    let next_idx = WAYPOINTS.iter().position(|&w| w == next)
        .expect("invalid next char") as i32;
    let n = WAYPOINTS.len() as i32;
    let mut distance = (next_idx + n  - current_idx) % n;
    if distance == 0 {
        distance = n;
    }
    println!("distance from {} to {} is: {}", current_idx, next_idx, distance);
    *moves += distance as usize;
    return next;
}


fn read_data_file() -> Vec<char> {
    let mut path = env::current_dir().expect("");
    path.push("./data.txt");
    let data = fs::read_to_string(&path).expect("");
    data.chars().collect()
}


fn solution1() -> () {
    let mut x: usize = 0;
    let instructions = read_data_file();
    let mut current = WAYPOINTS[0];
    for i in instructions{
        current = move_next(current, i, &mut x);
    }
    println!("{}", x);
}

fn get_furthest_move(current: char, available_moves: [i32; WAYPOINTS.len()]) -> char {
    let mut k = WAYPOINTS.iter().position(|c| c == &current).expect("invalid");
    while available_moves[k] <= 0 {
        k = (k + WAYPOINTS.len() - 1) % WAYPOINTS.len();
    }
    println!("best move: {}", WAYPOINTS[k]);
    WAYPOINTS[k] // this assumes that at least one entry is non zero
}


fn solution2() {
    // read and count instructions
    let instructions = read_data_file();
    let mut counts: [i32; WAYPOINTS.len()] = [0; WAYPOINTS.len()];
    for i in instructions {
        let pos = WAYPOINTS.iter().position(|c| c == &i).expect("invalid instruction");
        counts[pos] += 1;
    }

    let mut moves: usize = 0;
    let mut current = WAYPOINTS[0];
    // as long as there are moves available ...
    while counts.iter().any(|cnt| cnt > &0) {
        let nxt = get_furthest_move(current, counts);
        let nxt_idx = WAYPOINTS.iter().position(|c| c == &nxt).expect("msg");
        current = move_next(current, nxt, &mut moves);
        counts[nxt_idx] -= 1;
    }
    println!("distance: {}", moves);
}

fn main() {
    // solution1();
    solution2();
}



