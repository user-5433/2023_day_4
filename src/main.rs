use std::fs::File;
use std::io::{BufRead, BufReader, Result};

fn get_card_points(card_data: &str) -> i32 {
    let mut parts = card_data.split('|');

    let winning_str = parts.next().unwrap();
    let numbers_str = parts.next().unwrap();

    let winning: Vec<&str> = winning_str.split_whitespace().collect();
    let numbers = numbers_str.split_whitespace();

    let mut count_success = 0;

    for number in numbers {
        if winning.contains(&number) {
            count_success += 1;
        }
    }

    if count_success == 0 {
        return 0;
    }

    2_i32.pow(count_success - 1)

}

fn sum_part_1() -> Result<i32> {
    let file = File::open("data.txt")?;
    let reader = BufReader::new(file);
    let mut total = 0;

    for line in reader.lines() {
        let line = line?;
        println!("{line}");

        let (_, card) = line.split_once(':').unwrap();

        total+=get_card_points(card)
    }

    Ok(total)
}

fn get_card_points_2(card_data: &str) -> i32 {
    let mut parts = card_data.split('|');

    let winning_str = parts.next().unwrap();
    let numbers_str = parts.next().unwrap();

    let winning: Vec<&str> = winning_str.split_whitespace().collect();
    let numbers = numbers_str.split_whitespace();

    let mut count_success = 0;

    for number in numbers {
        if winning.contains(&number) {
            count_success += 1;
        }
    }

    count_success
}

fn sum_part_2() -> Result<i32> {
    let file = File::open("data.txt")?;
    let reader = BufReader::new(file);

    let mut wins: Vec<i32> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let (_, card) = line.split_once(':').unwrap();

        wins.push(get_card_points_2(card));
    }

    let mut numbers = vec![1; wins.len()];

    for i in 0..numbers.len() {
        let copied = numbers[i];
        let win = wins[i] as usize;

        for index in i + 1..=(i + win).min(numbers.len() - 1) {
            numbers[index] += copied;
        }
    }

    Ok(numbers.iter().sum())
}


fn main() {
    match sum_part_1() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
    match sum_part_2() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}