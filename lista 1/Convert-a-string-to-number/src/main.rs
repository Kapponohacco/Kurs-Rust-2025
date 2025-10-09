fn string_to_number(s: &str) -> i32 {
    s.parse::<i32>().unwrap()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn string_to_number1() {
        assert_eq!(string_to_number("1234"), 1234);
    }
    #[test]
    fn string_to_number2() {
        assert_eq!(string_to_number("605"), 605);
    }
    #[test]
    fn string_to_number3() {
        assert_eq!(string_to_number("-7"), -7);
    }
    #[test]
    fn string_to_number4() {
        assert_eq!(string_to_number("000"), 0);
    }
    #[test]
    fn string_to_number5() {
        assert_eq!(string_to_number("001"), 1);
    }

}
