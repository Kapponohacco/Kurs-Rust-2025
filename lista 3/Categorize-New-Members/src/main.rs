fn open_or_senior(data: Vec<(i32, i32)>) -> Vec<String> {
    data.iter().map(|&(age,handicap)| if age >= 55 && handicap > 7
    {"Senior".to_string()}
    else
    {"Open".to_string()}).collect()
}

fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        let input = vec![(45, 12), (55, 21), (19, -2), (104, 20)];
        let expected = vec!["Open", "Senior", "Open", "Senior"];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_all_seniors() {
        let input = vec![(60, 10), (70, 15), (90, 8)];
        let expected = vec!["Senior", "Senior", "Senior"];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_all_open() {
        let input = vec![(30, 5), (54, 8), (20, 10), (40, 0)];
        let expected = vec!["Open", "Open", "Open", "Open"];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_age_under() {
        let input = vec![(54, 9)];
        let expected = vec!["Open"];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_handicap_under() {
        let input = vec![(55, 7)];
        let expected = vec!["Open"];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_exact() {
        let input = vec![(55, 8)];
        let expected = vec!["Senior"];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_negative_handicap() {
        let input = vec![(80, -2)];
        let expected = vec!["Open"];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_mixed() {
        let input = vec![(60, 6), (40, 12), (55, 9), (20, 0)];
        let expected = vec!["Open", "Open", "Senior", "Open"];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_empty() {
        let input: Vec<(i32, i32)> = vec![];
        let expected: Vec<&str> = vec![];
        assert_eq!(open_or_senior(input), expected);
    }

    #[test]
    fn test_whatever() {
        let input = vec![(200, 100), (0, 0), (55, 8)];
        let expected = vec!["Senior", "Open", "Senior"];
        assert_eq!(open_or_senior(input), expected);
    }
}