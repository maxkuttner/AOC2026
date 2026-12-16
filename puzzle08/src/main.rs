use regex::Regex;
use std::assert_eq;
use std::println;
//

fn solution01() {
    let pwd_start: usize = 1268;
    let pwd_len: usize = 16;
    let mut start: Vec<char> = "krtmwjgn".to_string().chars().collect();

    let mut k = 0;
    while start.len() < pwd_start + pwd_len {
        let new_string: Vec<char> = start[k..2 * k + 1].iter().rev().copied().collect();
        start.extend(&new_string); // 1: [0..1] 2: [1..1+2] 3: [2..2+3] => [k..2 * k + 1] 
        println!("{:?} + {:?}", &start, &new_string);
        k += 1;
    }
    let res: String = start[pwd_start - 1..pwd_start + pwd_len - 1]
        .iter()
        .collect();
    println!("password: {res}");
}

fn get_pass_n(j: usize, len: usize) -> usize {
    if j < len {
        return 0;
    }

    let mut l = 0 as usize;
    let mut r = (2 * (j - l) + 1) as usize;

    while l < r {
        let mut m = l + (r - l) / 2;

        // condition: we want to find the smallest n (here m)
        // such that this condition holds because this will give us the upper
        // bound for the pass/block the jth index is in.
        if (m as u128) * (m as u128 + 1) > 2 * (j - len) as u128 {
            r = m;
        } else {
            l = m + 1;
        }
    }
    return l;
}

fn traceback_char(j: usize, len: usize, seed: &str) -> char {
    let mut j = j;

    while j >= len {
        // 1) binary search to get n (i.e. the nth pass which j stems from)
        let n = get_pass_n(j, len);
        let lower_n = n * (n - 1) / 2 + len;
        let offset = j - lower_n;
        j = 2 * n - 2 - offset;
    }
    seed.chars().nth(j).unwrap()
}

fn solution02() {
    let pwd_start: usize = 1268 + 100000000000000;
    let pwd_len: usize = 16;
    let seed = "krtmwjgn";
    // let c = traceback_char(pwd_start, seed.len(), seed);
    let pass: String = (0..pwd_len)
        .map(|j| traceback_char(pwd_start + j - 1, seed.len(), seed))
        .collect();
    println!("password: {pass}");
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_traceback_char() {
        let pwd_start: usize = 100000000000060;
        let seed = "abcde";
        let c = traceback_char(pwd_start, seed.len(), seed);
        assert_eq!(c, 'd')
    }
}

fn main() {
    //solution01();
    solution02();
}
