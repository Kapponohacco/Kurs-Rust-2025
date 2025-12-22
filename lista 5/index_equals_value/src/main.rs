
fn index_equals_value(arr: &[i32]) -> i32 {
    let mut l = 0;
    let mut r = arr.len() - 1;
    while l<r{
        let mid = (l+r)/2;
        if arr[mid] < mid as i32 {
            l = mid + 1;
        }
        else{
            r = mid;
        }
    }
    if arr[r] == r as i32 {
        r as i32
    } else { 
        -1
    }
}


fn main() {
    let arr = vec![-5, 1, 2, 3, 4, 5, 7, 10, 15];
    index_equals_value(&arr);
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small() {
        let arr = vec![-3, 0, 1, 3, 10];
        let expected = 3;
        assert_eq!(index_equals_value(&arr), expected);
    }

    #[test]
    fn test_multiple() {
        let arr = vec![-5, 1, 2, 3, 4, 5, 7, 10, 15];
        let expected = 1;
        assert_eq!(index_equals_value(&arr), expected);
    }

    #[test]
    fn test_no_match() {
        let arr = vec![9, 10, 11, 12, 13, 14];
        let expected = -1;
        assert_eq!(index_equals_value(&arr), expected);
    }

    #[test]
    fn test_one_element() {
        let arr = vec![0];
        let expected = 0;
        assert_eq!(index_equals_value(&arr), expected);
    }
    
    #[test]
    fn test_all_elements() {
        let arr = vec![0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16];
        let expected = 0;
        assert_eq!(index_equals_value(&arr), expected);
    }
}