fn john_and_ann(n:i32, c:char) ->Vec<i32>{
    let mut j:Vec<i32> = vec![];
    let mut a:Vec<i32> = vec![];

    j.push(0);
    a.push(1);
    let mut k = 1;
    while k< n {
        let p1:i32 = j[k as usize -1];
        let p2:i32 = a[k as usize -1];
        j.push(k-a[p1 as usize]);
        a.push(k-j[p2 as usize]);
        k+=1;
    }
    if c == 'a'{
        a
    }
    else {
        j
    }
}

fn john(n: i32) -> Vec<i32> {
    john_and_ann(n,'j')
}

fn ann(n: i32) -> Vec<i32> {
    john_and_ann(n,'a')
}

fn sum_john(n: i32) -> i32 {
    john_and_ann(n,'j').into_iter().sum()
}

fn sum_ann(n: i32) -> i32 {
    john_and_ann(n,'a').into_iter().sum()
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_john() {
        assert_eq!(john(11), vec![0, 0, 1, 2, 2, 3, 4, 4, 5, 6, 6]);
        assert_eq!(john(14), vec![0, 0, 1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 7, 8]);
    }
    #[test]
    fn test_ann() {
        assert_eq!(ann(6), vec![1, 1, 2, 2, 3, 3]);
        assert_eq!(ann(15), vec![1, 1, 2, 2, 3, 3, 4, 5, 5, 6, 6, 7, 8, 8, 9]);
    }
    #[test]
    fn test_sum_john() {
        assert_eq!(sum_john(75), 1720);
        assert_eq!(sum_john(78), 1861);
    }
    #[test]
    fn test_sum_ann() {
        assert_eq!(sum_ann(115), 4070);
        assert_eq!(sum_ann(150), 6930);
    }
    #[test]
    fn test_john_and_ann() {
        assert_eq!(john(1), vec![0]);
        assert_eq!(ann(1), vec![1]);
    }
}