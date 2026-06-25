use std::io::{self, Read};

use counting_rooms::count_rooms_dfs;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();
    let m: usize = iter.next().unwrap().parse().unwrap();

    let mut grid = Vec::with_capacity(n);

    for _ in 0..n {
        let row: Vec<char> = iter.next().unwrap().chars().collect();
        assert_eq!(row.len(), m);
        grid.push(row);
    }

    println!("{}", count_rooms_dfs(&grid));
}