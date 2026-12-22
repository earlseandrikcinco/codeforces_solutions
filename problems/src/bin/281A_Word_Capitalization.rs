/*
Problem 281A

A. Word Capitalization
time limit per test2 seconds
memory limit per test256 megabytes


*/


use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let first_char = input.chars().nth(0).unwrap();


    let capitalized = format!("{}{}", first_char.to_uppercase(), &input[1..]);

    println!("{}", capitalized); 

}