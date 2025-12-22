use std::cmp::Ordering;

fn good_vs_evil(good: &str, evil: &str) -> String {
    let good_worth = [1, 2, 3, 3, 4, 10];
    let evil_worth = [1, 2, 2, 2, 3, 5, 10];
    let good_strength = good.split_whitespace().enumerate()
        .fold(0, |sum, word| sum + good_worth.get(word.0).unwrap() * word.1.parse::<i32>().unwrap());
    let evil_strength = evil.split_whitespace().enumerate()
        .fold(0, |sum, word| sum + evil_worth.get(word.0).unwrap() * word.1.parse::<i32>().unwrap());
    match good_strength.cmp(&evil_strength) {
        Ordering::Greater => "Battle Result: Good triumphs over Evil".to_string(),
        Ordering::Equal => "Battle Result: No victor on this battle field".to_string(),
        Ordering::Less => "Battle Result: Evil eradicates all trace of Good".to_string()
    }
}

fn main() {
    println!("Hello, world!");
}
