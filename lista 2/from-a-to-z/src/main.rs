fn gimme_the_letters(sp: &str) -> String {
    let mut chars = sp.chars();
    let start = chars.next().unwrap();
    let end = chars.last().unwrap();

    (start  ..= end)
        .collect()
}

fn main() {
    println!("{}", gimme_the_letters("a-z")); // "abcdefghijklmnopqrstuvwxyz"
    println!("{}", gimme_the_letters("h-o")); // "hijklmno"
    println!("{}", gimme_the_letters("Q-Z")); // "QRSTUVWXYZ"
    println!("{}", gimme_the_letters("J-J")); // "J"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gimme_the_letters1() {
        assert_eq!(gimme_the_letters("a-z"),"abcdefghijklmnopqrstuvwxyz");
    }
    #[test]
    fn gimme_the_letters2() {
        assert_eq!(gimme_the_letters("h-o"), "hijklmno")
    }
    #[test]
    fn gimme_the_letters3() {
        assert_eq!(gimme_the_letters("Q-Z"), "QRSTUVWXYZ")
    }
    #[test]
    fn gimme_the_letters4() {
        assert_eq!(gimme_the_letters("J-J"), "J")
    }
    #[test]
    fn gimme_the_letters5() {
        assert_eq!(gimme_the_letters("A-B"), "AB")
    }
}