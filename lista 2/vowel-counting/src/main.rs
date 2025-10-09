fn get_count(string: &str) -> usize {
    string.matches(|x| "aeiou".contains(x)).count()
}

fn main() {

}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vowel_counting1() {
        assert_eq!(get_count("abracadabra"), 5);
    }
    #[test]
    fn vowel_counting2() {
        assert_eq!(get_count("aaaacadabra"), 7);
    }
    #[test]
    fn vowel_counting3() {
        assert_eq!(get_count("bcdfghjklmn"), 0);
    }
    #[test]
    fn vowel_counting4() {
        assert_eq!(get_count("aeiou"), 5);
    }

    #[test]
    fn vowel_counting5() {
        assert_eq!(get_count("bbbbbbbbbbbbbbbbbbbbbbbbbbbbabbbbbb"), 1);
    }

}