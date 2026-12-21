/*
Problem 236A

A. Boy or Girl
time limit per test1 second
memory limit per test256 megabytes

*/

use std::collections::HashSet;
use std::io;

fn main() {

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");


    let chars: Vec<char> = input.chars().collect();

    let mut unique_characters = HashSet::new();

    for i in 0..chars.len() {
        
        unique_characters.insert(chars[i]);
        
    }


    println!("{}", is_boy_or_girl(&unique_characters));

}

fn is_boy_or_girl<T>(unique_character_count: &HashSet<T>) -> &str {
    if unique_character_count.len() % 2 == 0 {
        "CHAT WITH HER!"
    } else {
        "IGNORE HIM!"
    }
}