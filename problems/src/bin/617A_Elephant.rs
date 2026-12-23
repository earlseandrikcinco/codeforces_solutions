/* 
Problem 617A

A. Elephant
time limit per test1 second
memory limit per test256 megabytes


*/

use std::io;

fn main() {

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let coordinate:i64 = input.trim().parse::<i64>().unwrap();


    let mut steps:i64 = 0;
    let mut counter:i64 = 0;

    loop {
       

        if 5 + steps <= coordinate {
            steps = steps + 5;
            counter = counter + 1;

        } else if 4 + steps <= coordinate {
            steps = steps + 4;
            counter = counter + 1;
            
        } else if 3 + steps <= coordinate {
            steps = steps + 3;
            counter = counter + 1;
    
        } else if 2 + steps <= coordinate {
            steps = steps + 2;
            counter = counter + 1;

        } else if 1 + steps <= coordinate {
            steps = steps + 1;
            counter = counter + 1;
        } else {
            break;
        }

    }

    println!("{}", counter);


}