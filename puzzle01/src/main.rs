use std::collections::HashMap;
use std::{env};
use std::{fs, println};

// fn readInput() {
//     // how do I actually read input in rust?
//     //
// }


fn read_data_file() -> String {
    let mut path = env::current_dir().expect("cant get current dir");
    path.push("./data.txt");
   let data = fs::read_to_string(&path).expect("cant find file");
   data
}


fn solution1() -> () {
    let data = read_data_file();
    let nums: Vec<i32> = data
        .lines()
        .map(|line| line.trim().parse::<i32>().expect("not a number"))
        .collect();
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }
    //get the top 3
    let mut items: Vec<(&i32, &usize)> = counts.iter().collect();
    items.sort_by(|a, b| b.1.cmp(a.1));
    let res: i32 = items.iter().take(3).map(|&(v,_)| v).product(); 
    println!("{}", res);
}

fn solution2() -> () {
    let data = read_data_file();
    let nums: Vec<i32> = data
        .lines()
        .map(|line| line.trim().parse::<i32>().expect("not a number"))
        .collect();
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }
    //get the top 3
    let mut items: Vec<(&i32, &usize)> = counts.iter().collect();
    items.sort_by(|a, b| a.1.cmp(b.1));
    let res: i32 = items.iter().take(3).map(|&(v,_)| v).product(); 
    println!("{}", res);
}
fn main() {
    // solution1();
    solution2();
}
