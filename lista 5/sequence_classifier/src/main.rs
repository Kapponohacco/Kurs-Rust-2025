#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Order {
    Unordered,
    Increasing,
    NotDecreasing,
    Decreasing,
    NotIncreasing,
    Constant,
}


fn sequence_classifier(arr: &[i32]) -> Order {
    use Order::*;

    if arr.len() == 1 {
        return Constant
    }
    let mut increasing = false;
    let mut decreasing = false;
    let mut constant = false;
    arr.windows(2).for_each(|a| {match (a[0] > a[1], a[0]< a[1]){
        (true, _) => decreasing = true,
        (false, true) => increasing = true,
        (false, false) => constant = true
    }
    });

    match (increasing, decreasing,constant) {
        (true,false,false) => Increasing,
        (true,false,true) => NotDecreasing,
        (false,true,false) => Decreasing,
        (false,true,true) => NotIncreasing,
        (false,false,true) => Constant,
        _ => Unordered
    }
}

fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;
    use Order::*;

    #[test]
    fn test1() {
        assert_eq!(sequence_classifier(&[3,5,8,9,14,23]), Increasing)
    }
    #[test]
    fn test2() {
        assert_eq!(sequence_classifier(&[3,5,8,1,14,3]), Unordered)
    }
    #[test]
    fn test3() {
        assert_eq!(sequence_classifier(&[3,5,8,8,14,14]), NotDecreasing)
    }
    #[test]
    fn test4() {
        assert_eq!(sequence_classifier(&[14,9,8,5,3,1]), Decreasing)
    }
    #[test]
    fn test5() {
        assert_eq!(sequence_classifier(&[8,8,8,8,8,8]), Constant)
    }
    #[test]
    fn test6() {
        assert_eq!(sequence_classifier(&[14,14,8,8,5,3]), NotIncreasing)
    }

}
