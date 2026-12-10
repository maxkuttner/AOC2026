use nalgebra::DMatrix;
use regex::Regex;
use std::collections::{HashMap};
use std::fs::{File};
use std::io::{BufRead, BufReader};
use std::{env, println};


type Location = (i32, i32);
type Locations = HashMap<String, Location>;
type Distance = HashMap<(String, String), Location>;
// (midpoint, end1, end2): a word can be the midpoint of several pairs, so keep every line
type Betweens = Vec<(String, String, String)>;


fn parse_text(
    s: &str,
    locations: &mut Locations,
    distance: &mut Distance,
    between: &mut Betweens,
) {
    let re_location = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
    let re_distance = Regex::new(r"^(\w+) is (.+),(.+) from (\w+)$").unwrap();
    let re_between = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    if let Some(caps) = re_location.captures(s) {
        let name = caps[1].to_string();
        let x: i32 = caps[2].parse().unwrap();
        let y: i32 = caps[3].parse().unwrap();
        locations.insert(name, (x, y));
    }

    if let Some(caps) = re_distance.captures(s) {
        let word1 = caps[1].to_string();
        let dx: i32 = caps[2].parse().unwrap();
        let dy: i32 = caps[3].parse().unwrap();
        let word2 = caps[4].to_string();
        distance.insert((word1, word2), (dx, dy)); // word1 = word2 + d
    }

    if let Some(caps) = re_between.captures(s) {
        let word1 = caps[1].to_string();
        let word2 = caps[2].to_string();
        let word3 = caps[3].to_string();
        between.push((word1, word2, word3));
    }
}


fn read_data() -> (Locations, Distance, Betweens) {
    // idea: create a hashmap with {letter: location}
    let mut path = env::current_dir().expect("path not found");
    path.push("./data.txt");
    let file = File::open(path).expect("file could not be opened");
    let buf_reader = BufReader::new(file);

    let mut locations = HashMap::new();
    let mut distance = HashMap::new();
    let mut between = Vec::new();

    for line in buf_reader.lines() {
        let line = line.expect("line could not be read");
        parse_text(&line, &mut locations, &mut distance, &mut between);
    }

    (locations, distance, between)
}


/// Build the linear system   A * W = B   from the input lines.
///   A  : m×n matrix, one row per input line, one column per word
///   W  : n×2 unknown locations, row = word, columns = (x, y)
///   B  : m×2 right-hand side, columns = (x, y)
/// Every relation is the same for x and y, so both columns share the same A.
/// Also returns word -> column, to find a word's row in W.
fn build_system(
    locations: &Locations,
    distance: &Distance,
    between: &Betweens,
) -> (DMatrix<f64>, DMatrix<f64>, HashMap<String, usize>) {
    // give every word a column number
    let mut index: HashMap<String, usize> = HashMap::new();
    let all_words = locations
        .keys()
        .chain(distance.keys().flat_map(|(a, b)| [a, b]))
        .chain(between.iter().flat_map(|(m, a, b)| [m, a, b]));
    for w in all_words {
        let next = index.len();
        index.entry(w.clone()).or_insert(next);
    }

    let rows = locations.len() + distance.len() + between.len();
    let mut a = DMatrix::<f64>::zeros(rows, index.len());
    let mut b = DMatrix::<f64>::zeros(rows, 2);
    let mut r = 0;

    // "W is at x,y"            ->  1*W = (x, y)
    for (w, &(x, y)) in locations {
        a[(r, index[w])] = 1.0;
        b[(r, 0)] = x as f64;
        b[(r, 1)] = y as f64;
        r += 1;
    }
    // "A is dx,dy from B"      ->  A = B + d   ->  1*A - 1*B = (dx, dy)
    for ((w1, w2), &(dx, dy)) in distance {
        a[(r, index[w1])] += 1.0;
        a[(r, index[w2])] -= 1.0;
        b[(r, 0)] = dx as f64;
        b[(r, 1)] = dy as f64;
        r += 1;
    }
    // "M is between A and B"   ->  M = (A + B) / 2   ->  2*M - A - B = (0, 0)
    for (m, w1, w2) in between {
        a[(r, index[m])] += 2.0;
        a[(r, index[w1])] -= 1.0;
        a[(r, index[w2])] -= 1.0;
        r += 1;
    }

    (a, b, index)
}

/// Location of `word`, if the input lines determine it uniquely.
fn locate(word: &str, locations: &Locations, distance: &Distance, between: &Betweens) -> Option<Location> {
    // singular values below this count as 0 when computing the rank
    const EPS: f64 = 1e-8;

    let (a, b, index) = build_system(locations, distance, between);
    let col = *index.get(word)?;

    let svd = a.clone().svd(true, true);
    let rank = svd.rank(EPS);

    let m = a.nrows();
    let mut extended = a.insert_row(m, 0.0);
    extended[(m, col)] = 1.0;
    let rank_extended = extended.svd(false, false).rank(EPS);

    if rank_extended > rank {
        // if the rank of the extended matrix is somehow higher than the location of the word
        // cannot be determined by the given Matrix/Data
        return None;
    }

    // one solve for both coordinates: W is n×2, row `col` = (x, y) of word
    let w = svd.solve(&b, EPS).ok()?;
    let (x, y) = (w[(col, 0)], w[(col, 1)]);

    Some((x.round() as i32, y.round() as i32))
}

fn solution01() {
    let (locations, distance, between) = read_data();
    println!("SHOVEL is at {:?}", locate("SHOVEL", &locations, &distance, &between));
}

fn solution02() {
    let (locations, distance, between) = read_data();
    println!("X is at {:?}", locate("X", &locations, &distance, &between));
}

fn main() {
    // solution01();
    solution02();
}
