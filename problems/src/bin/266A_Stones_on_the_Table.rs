/*
Problem 266A

A. Stones on the Table
time limit per test2 seconds
memory limit per test256 megabytes


*/

use std::io;

fn main() {

    let mut input_1 = String::new();
    io::stdin().read_line(&mut input_1).expect("Failed to read line");

    let mut input_2 = String::new();
    io::stdin().read_line(&mut input_2).expect("Failed to read line");

    let _num_of_stones:i64 = input_1.trim().parse::<i64>().unwrap(); //I do not understand the need for getting the first input
    let stones: Vec<char> = input_2.chars().collect();


    let mut counter = 0;


    for x in 0..stones.len().saturating_sub(1) {
        if stones[x].eq_ignore_ascii_case(&stones[x+1]) {
            counter += 1;
        }
    }

    println!("{}", counter)


}