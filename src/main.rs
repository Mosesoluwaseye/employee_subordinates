use std::io::{self, Read};

use employee_subordinates::count_subordinates_dfs;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();

    let bosses: Vec<usize> = (0..n.saturating_sub(1))
        .map(|_| iter.next().unwrap().parse().unwrap())
        .collect();

    let result = count_subordinates_dfs(n, &bosses);

    for (i, value) in result.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", value);
    }

    println!();
}