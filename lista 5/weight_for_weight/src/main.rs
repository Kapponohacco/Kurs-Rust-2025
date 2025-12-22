fn order_weight(s: &str) -> String {
    let mut tuples_with_weight: Vec<_> = s.split_whitespace().map(|num| {
            let weight: u32 = num.chars().map(|c| c.to_digit(10).unwrap()).sum();
            (weight, num)
        }).collect();

    tuples_with_weight.sort_by(|f, s| f.cmp(s));

    tuples_with_weight.into_iter().map(|(_,s)| s).collect::<Vec<_>>().join(" ")
}
// let mut numbers = s.split_whitespace().collect::<Vec<_>>();
// numbers.sort();
// numbers.sort_by_key(|s| s.chars().flat_map(|c| c.to_digit(10)).sum::<u32>());
// numbers.join(" ")
fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_case() {
        let input = "56 65 74 100 99 68 86 180 90";
        let expected = "100 180 90 56 65 74 68 86 99";
        assert_eq!(order_weight(input), expected);
    }

    #[test]
    fn test_same_weights_lexicographic() {
        // 103 and 121 both have weight 4, 103 comes before 121 lexicographically
        let input = "103 121 40";
        let expected = "103 121 40";
        assert_eq!(order_weight(input), expected);
    }

    #[test]
    fn test_single_number() {
        let input = "42";
        let expected = "42";
        assert_eq!(order_weight(input), expected);
    }

    #[test]
    fn test_empty_string() {
        let input = "";
        let expected = "";
        assert_eq!(order_weight(input), expected);
    }

    #[test]
    fn test_leading_trailing_and_multiple_spaces() {
        // Also tests that whitespace is normalized
        let input = "  200  123  90  ";
        let expected = "200 123 90"; // weights: 2, 6, 9 → sorted: 2,6,9
        assert_eq!(order_weight(input), expected);
    }
}
