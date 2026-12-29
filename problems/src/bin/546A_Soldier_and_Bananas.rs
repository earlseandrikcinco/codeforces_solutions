/*
Problem 546A

A. Soldier and Bananas
time limit per test1 second
memory limit per test256 megabytes


*/

use std::io;

fn main() {

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let cost_dollar_bananas: Vec<i64> = input.split_whitespace().map(|s| s.parse::<i64>().unwrap()).collect();

    let mut cost = 0;
    for i in 1..cost_dollar_bananas[2] + 1 {
        cost += i * cost_dollar_bananas[0];
    }

    let mut dollars = cost_dollar_bananas[1];


    if dollars < cost {
        dollars = cost - dollars;
    } else {
        dollars = 0;
    }


    println!("{}", dollars);
}