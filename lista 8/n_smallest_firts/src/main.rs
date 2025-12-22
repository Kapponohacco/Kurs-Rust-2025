fn first_n_smallest (arr: &[i32], n: usize) -> Vec<i32> {
    let mut with_index: Vec<(i32, usize)> = arr.iter().cloned().enumerate().map(|(i, v)| (v, i)).collect();
    with_index.sort_by_key(|&(i, _)| i);
    let mut head: Vec<(i32, usize)> = with_index.into_iter().take(n).collect();
    head.sort_by_key(|&(_, j)| j);
    head.into_iter().map(|(i, _)| i).collect()
}



fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic1() {
        assert_eq!(first_n_smallest(&[1, 2, 3, 4, 5], 3), [1, 2, 3]);
        assert_eq!(first_n_smallest(&[5, 4, 3, 2, 1], 3), [3, 2, 1]);
    }
    #[test]
    fn test_basic2() {
        assert_eq!(first_n_smallest(&[1, 2, 3, 1, 2], 3), [1, 2, 1]);
        assert_eq!(first_n_smallest(&[1, 2, 3, -4, 0], 3), [1, -4, 0]);
    }
    #[test]
    fn test_basic3() {
        assert_eq!(first_n_smallest(&[1, 2, 3, 4, 5], 0), []);
        assert_eq!(first_n_smallest(&[1, 2, 3, 4, 5], 5), [1, 2, 3, 4, 5]);
    }
    #[test]
    fn test_basic4() {
        assert_eq!(first_n_smallest(&[1, 2, 3, 4, 2], 4), [1, 2, 3, 2]);
        assert_eq!(first_n_smallest(&[2, 1, 2, 3, 4, 2], 2), [2, 1]);
    }
    #[test]
    fn test_basic5() {
        assert_eq!(first_n_smallest(&[2, 1, 2, 3, 4, 2], 3), [2, 1, 2]);
        assert_eq!(first_n_smallest(&[2, 1, 2, 3, 4, 2], 4), [2, 1, 2, 2]);
    }
}