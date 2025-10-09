fn count_bits(n: i64) -> u32 {
    n.count_ones()
}

fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_count_bits1() {
        assert_eq!(count_bits(0), 0);
    }
    #[test]
    fn test_count_bits2() {
        assert_eq!(count_bits(1), 1)
    }
    #[test]
    fn test_count_bits3() {
        assert_eq!(count_bits(64), 1)
    }
    #[test]
    fn test_count_bits4() {
        assert_eq!(count_bits(31), 5)
    }
    #[test]
    fn test_count_bits5() { 
        assert_eq!(count_bits(11), 3)
    }
}
