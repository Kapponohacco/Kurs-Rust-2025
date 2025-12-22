fn wave(s: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    for (i, c) in s.char_indices() {
        if c == ' ' {
            continue;
        }

        let mut chars: Vec<char> = s.chars().collect();
        chars[i] = c.to_ascii_uppercase();
        result.push(chars.into_iter().collect());
    }
    result
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello() {
        let expect = ["Hello", "hEllo", "heLlo", "helLo", "hellO"];
        assert_eq!(wave("hello"), expect);
    }
    #[test]
    fn test_Codewars() {
        let expect = ["Codewars", "cOdewars", "coDewars", "codEwars", "codeWars", "codewArs", "codewaRs", "codewarS"];
        assert_eq!(wave("codewars"), expect);
    }
    #[test]
    fn test_nothing() {
        let expect: [&str; 0] = [];
        assert_eq!(wave(""), expect);
    }
    #[test]
    fn test_whitespace() {
        let expect = ["Two words", "tWo words", "twO words", "two Words", "two wOrds", "two woRds", "two worDs", "two wordS"];
        assert_eq!(wave("two words"), expect);
    }
    #[test]
    fn test_gaps() {
    let expect = [" Gap ", " gAp ", " gaP "];
        assert_eq!(wave(" gap "), expect);
    }
}
