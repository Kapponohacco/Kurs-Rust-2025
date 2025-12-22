pub fn largest_difference(data: &[i32]) -> usize {
    let n = data.len();
    if n == 0 {
        return 0;
    }

    let mut left_mins: Vec<(usize, i32)> = Vec::new();
    let mut current_min = i32::MAX;
    for (i, &v) in data.iter().enumerate() {
        if v <= current_min {
            current_min = v;
            left_mins.push((i, v));
        }
    }

    let mut right_maxs: Vec<(usize, i32)> = Vec::new();
    let mut current_max = i32::MIN;
    for (j, &v) in data.iter().enumerate().rev() {
        if v >= current_max {
            current_max = v;
            right_maxs.push((j, v));
        }
    }
    right_maxs.reverse();

    let mut best = 0usize;
    let (mut i, mut j) = (0usize, 0usize);

    while i < left_mins.len() && j < right_maxs.len() {
        let (idx_l, val_l) = left_mins[i];
        let (idx_r, val_r) = right_maxs[j];

        if idx_r >= idx_l && val_l <= val_r {
            best = best.max(idx_r - idx_l);
            j += 1;
        } else {
            i += 1;
        }
    }

    best
}


fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;

    const ERR_MSG: &str = "\nYour result (left) did not match the expected output (right)";

    fn dotest(data: &[i32], expected: usize) {
        assert_eq!(largest_difference(data), expected, "{ERR_MSG} with data = {data:?}")
    }

    #[test]
    fn test_1() {
        dotest(&[9, 4, 1, 10, 3, 4, 0, -1, -2], 4);
    }
    #[test]
    fn test_2() {
        dotest(&[3, 2, 1], 0);
    }
    #[test]
    fn test_3() {
        dotest(&[1, 2, 3], 2);
    }
    #[test]
    fn test_4() {
        dotest(&[9, 4, 1, 2, 3, 0, -1, -2], 2);
    }
    #[test]
    fn test_5() {
        dotest(&[78, 88, 64, 94, 17, 91, 57, 69, 38, 62, 13, 17, 35, 15, 20], 10);
    }
}
