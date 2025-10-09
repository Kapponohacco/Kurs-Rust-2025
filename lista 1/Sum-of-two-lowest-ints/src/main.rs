/*
use itertools::Itertools;

fn sum_two_smallest_numbers(numbers: &[u32]) -> u32 {
    numbers.iter().k_smallest(2).sum()
}
^^^^ fajne rozw (minimalnie wolniejsze?), trzeba pamietac o itertools*/
fn sum_two_smallest_numbers(numbers: &[u32]) -> u32 {
    let mut min1 = u32::MAX;
    let mut min2 = u32::MAX;

    for &n in numbers {
        if n < min1 {
            min2 = min1;
            min1 = n;
        }
        else if n < min2 {
            min2 = n;
        }
    }
    min1+min2
}

fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sum_two_smallest_numbers1() {
        assert_eq!(sum_two_smallest_numbers(&[2,5,7,1,9]),3)
    }
    #[test]
    fn sum_two_smallest_numbers2() {
        assert_eq!(sum_two_smallest_numbers(&[2,5,7,0,0]),0)
    }
    #[test]
    fn sum_two_smallest_numbers3() {
        assert_eq!(sum_two_smallest_numbers(&[2,5,7,10,9]),7)
    }
    #[test]
    fn sum_two_smallest_numbers4() {
        assert_eq!(sum_two_smallest_numbers(&[2,10]),12)
    }
    #[test]
    fn sum_two_smallest_numbers5() {
        assert_eq!(sum_two_smallest_numbers(&[8,9,9,91,1,1,1,2,11,11]),2)
    }


}