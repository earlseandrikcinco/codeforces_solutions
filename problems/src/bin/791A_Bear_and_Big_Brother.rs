/*
Problem 791A

A. Bear and Big Brother
time limit per test1 second
memory limit per test256 megabytes


*/


use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let mut weight: Vec<i64> = input.split_whitespace().map(|s| s.parse::<i64>().unwrap()).collect();

    let mut counter = 0;
    
    loop {
        if weight[0] > weight[1] {
            break;
        } else {
            weight[0] = weight[0] * 3;
            weight[1] = weight[1] * 2;
            counter = counter + 1;
        }
    }

    println!("{}", counter);

}