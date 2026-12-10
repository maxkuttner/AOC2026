use std::{collections::HashSet, println};

fn check_right(test_string: &mut Vec<char>, c: char, i: usize, k: usize, n: usize) -> bool {
    let mut x = 0;
    while i + x * k < n {
        if test_string[i + x * k] == '?' {
            test_string[i + x * k] = c;
        } else if test_string[i + x * k] != c {
            return false;
        }
        x += 1;
    }
    true
}

fn check_left(test_string: &mut Vec<char>, c: char, i: usize, k: usize) -> bool {
    let mut x = 0;
    while i + x * k >= 0 {
        if test_string[i + x * k] == '?' {
            test_string[i + x * k] = c;
        } else if test_string[i + x * k] != c {
            return false;
        }
        x -= 1;
    }
    true
}

fn check_for_all_ks(barcode: &str, ) {

    let mut k = 1; // start with k=1
    let mut done = false;
    while k < n && !done {
        let mut test_string: Vec<char> = barcode.chars().collect();
        for (i, c) in chars.iter() {
            if check_right(&mut test_string, *c, *i, k, n)
                && check_left(&mut test_string, *c, *i, k)
            {
                done = true;
                break;
            }
        }
        k += 1;
    }

}
// fn check(s: String, n: usize, k: usize,)
fn solution01() {
    let barcode = "rgbrgbrgbr";

    // chars which are known i.e. not ?
    let chars: Vec<(usize, char)> = barcode
        .chars()
        .enumerate()
        .filter(|&(_, c)| c != '?')
        .collect();
    let n = barcode.len();

}

fn main() {
    // solution01();
    let barcode = "rgbrgbrgbr";
    let chars_idx: Vec<usize> = barcode
        .chars()
        .enumerate()
        .filter(|&(i, c)| c != '?')
        .map(|(i, _)| i)
        .collect();
}
