fn summy(strng: &str) -> i32 {
    strng.split(" ").filter_map(|x| x.parse::<i32>().ok()).sum()
}

fn main() {
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_numbers() {
        assert_eq!(summy("1 2 3"), 6);
    }

    #[test]
    fn test_negative_numbers() {
        assert_eq!(summy("-1 -2 -3"), -6);
    }

    #[test]
    fn test_mixed_numbers() {
        assert_eq!(summy("10 -5 3"), 8);
    }

    #[test]
    fn test_extra_spaces() {
        assert_eq!(summy(" 4   5  6 "), 15);
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(summy(""), 0);
    }
}
