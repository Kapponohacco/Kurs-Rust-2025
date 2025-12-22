fn spin_words(words: &str) -> String {
    words.split_whitespace().map(|word|
        if word.len() >= 5 {
        word.chars().rev().collect::<String>()
    }
    else {
        word.to_string()
    }).collect::<Vec<_>>().join(" ")
}

fn main() {
    println!("Hello, world!");
    println!("{}", spin_words("The quick brown fox jumps over the lazy dog"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(spin_words("Welcome"), "emocleW");
    }
    #[test]
    fn another_test() {
        assert_eq!(spin_words("Hey fellow warriors"), "Hey wollef sroirraw");
    }
    #[test]
    fn whatever() {
        assert_eq!(spin_words("This is a test"), "This is a test");
    }
    #[test]
    fn test_once_again() {
        assert_eq!(spin_words("This is another test"), "This is rehtona test");
    }
    #[test]
    fn the_fifth_test() {
        assert_eq!(spin_words("You are almost to the last test"), "You are tsomla to the last test");
    }
}
