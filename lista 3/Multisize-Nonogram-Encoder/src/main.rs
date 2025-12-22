type Clues = Vec<Vec<u8>>;

pub fn encode(sol: &[&[u8]]) -> (Clues, Clues) {
    let rows = sol.len();
    let cols = sol[0].len();

    let mut row_clues = vec![Vec::new(); rows];
    let mut col_clues = vec![Vec::new(); cols];

    let mut col_counts = vec![0; cols];

    for row in 0..rows {
        let mut row_count = 0;

        for col in 0..cols {
            if sol[row][col] != 0 {
                row_count += 1;
                col_counts[col] += 1;
            }
            else {
                if row_count > 0 {
                    row_clues[row].push(row_count);
                    row_count = 0;
                }
                if col_counts[col] > 0 {
                    col_clues[col].push(col_counts[col]);
                    col_counts[col] = 0;
                }
            }
        }

        if row_count > 0 {
            row_clues[row].push(row_count);
        }
    }

    for col in 0..cols {
        if col_counts[col] > 0 {
            col_clues[col].push(col_counts[col]);
        }
    }

    (col_clues,row_clues)
}

//chunks_by

fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _0_should_encode_my_nonogram() {
        let my_nonogram: &[&[u8]] = &[
            &[0, 0, 0, 1, 0, 0, 0,1,  1, 0],
            &[0, 0, 1, 1, 1, 0, 1, 1, 1, 1],
            &[0, 0, 1, 1, 1, 1, 1, 1, 1, 1],
            &[0, 0, 0, 1, 1, 1, 1, 1, 1, 0],
            &[0, 0, 0, 0, 0, 1, 1, 0, 0, 0],
            &[0, 1, 0, 0, 0, 0, 1, 1, 0, 0],
            &[1, 0, 1, 0, 0, 0, 1, 1, 0, 0],
            &[1, 1, 1, 0, 0, 1, 1, 0, 0, 0],
            &[1, 1, 1, 0, 0, 1, 1, 1, 0, 1],
            &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        ];

        let clues_for_my_nonogram: (Clues, Clues) = (
            vec![
                vec![4],
                vec![1, 3],
                vec![2, 4],
                vec![4, 1],
                vec![3, 1],
                vec![3, 3],
                vec![9],
                vec![4, 2, 2],
                vec![4, 1],
                vec![2, 2],
            ],
            vec![
                vec![1, 2],
                vec![3, 4],
                vec![8],
                vec![6],
                vec![2],
                vec![1, 2],
                vec![1, 1, 2],
                vec![3, 2],
                vec![3, 3, 1],
                vec![10],
            ]
        );

        assert_eq!(
            encode(my_nonogram),
            clues_for_my_nonogram,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _1_should_encode_another_small_nonogram() {
        let small_nonogram: &[&[u8]] = &[
            &[0, 1, 0, 1, 0],
            &[1, 1, 1, 1, 1],
            &[1, 1, 1, 1, 1],
            &[0, 1, 1, 1, 0],
            &[0, 0, 1, 0, 0],
        ];

        let clues_for_small_nonogram: (Clues, Clues) = (
            vec![vec![2], vec![4], vec![4], vec![4], vec![2]],
            vec![vec![1, 1], vec![5], vec![5], vec![3], vec![1]]
        );

        assert_eq!(
            encode(small_nonogram),
            clues_for_small_nonogram,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _2_should_handle_empty_rows() {
        let nono1: &[&[u8]] = &[
            &[0, 0, 0, 0, 0],
            &[1, 1, 1, 1, 1],
            &[1, 1, 1, 1, 1],
            &[0, 1, 1, 1, 0],
            &[0, 0, 1, 0, 0],
        ];

        let clues_for_nono1: (Clues, Clues) = (
            vec![vec![2], vec![3], vec![4], vec![3], vec![2]],
            vec![vec![], vec![5], vec![5], vec![3], vec![1]]
        );

        assert_eq!(
            encode(nono1),
            clues_for_nono1,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _3_should_handle_empty_rows_and_columns() {
        let nono2: &[&[u8]] = &[
            &[0, 1, 0, 1, 0],
            &[1, 1, 0, 1, 1],
            &[1, 1, 0, 1, 1],
            &[0, 1, 0, 1, 0],
            &[0, 0, 0, 0, 0],
        ];

        let clues_for_nono2: (Clues, Clues) = (
            vec![vec![2], vec![4], vec![], vec![4], vec![2]],
            vec![vec![1, 1], vec![2, 2], vec![2, 2], vec![1, 1], vec![]]
        );

        assert_eq!(
            encode(nono2),
            clues_for_nono2,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _4_should_handle_single_cell_grid() {
        let single_cell_filled: &[&[u8]] = &[&[1]];
        let clues_filled: (Clues, Clues) = (vec![vec![1]], vec![vec![1]]);

        assert_eq!(
            encode(single_cell_filled),
            clues_filled,
            "your solution (left) did not match the expected clues (right)"
        );

        let single_cell_empty: &[&[u8]] = &[&[0]];
        let clues_empty: (Clues, Clues) = (vec![vec![]], vec![vec![]]);

        assert_eq!(
            encode(single_cell_empty),
            clues_empty,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _5_should_handle_all_filled_grid() {
        let all_filled: &[&[u8]] = &[
            &[1, 1, 1, 1],
            &[1, 1, 1, 1],
            &[1, 1, 1, 1],
        ];

        let clues_all_filled: (Clues, Clues) = (
            vec![vec![3], vec![3], vec![3], vec![3]],
            vec![vec![4], vec![4], vec![4]]
        );

        assert_eq!(
            encode(all_filled),
            clues_all_filled,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _6_should_handle_all_empty_grid() {
        let all_empty: &[&[u8]] = &[
            &[0, 0, 0, 0],
            &[0, 0, 0, 0],
            &[0, 0, 0, 0],
        ];

        let clues_all_empty: (Clues, Clues) = (
            vec![vec![], vec![], vec![], vec![]],
            vec![vec![], vec![], vec![]]
        );

        assert_eq!(
            encode(all_empty),
            clues_all_empty,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _7_should_handle_checkerboard_pattern() {
        let checkerboard: &[&[u8]] = &[
            &[1, 0, 1, 0, 1],
            &[0, 1, 0, 1, 0],
            &[1, 0, 1, 0, 1],
            &[0, 1, 0, 1, 0],
        ];

        let clues_checkerboard: (Clues, Clues) = (
            vec![vec![1, 1], vec![1, 1], vec![1, 1], vec![1, 1], vec![1, 1]],
            vec![vec![1, 1, 1], vec![1, 1], vec![1, 1, 1], vec![1, 1]]
        );

        assert_eq!(
            encode(checkerboard),
            clues_checkerboard,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _8_should_handle_diagonal_pattern() {
        let diagonal: &[&[u8]] = &[
            &[1, 0, 0, 0, 0],
            &[0, 1, 0, 0, 0],
            &[0, 0, 1, 0, 0],
            &[0, 0, 0, 1, 0],
            &[0, 0, 0, 0, 1],
        ];

        let clues_diagonal: (Clues, Clues) = (
            vec![vec![1], vec![1], vec![1], vec![1], vec![1]],
            vec![vec![1], vec![1], vec![1], vec![1], vec![1]]
        );

        assert_eq!(
            encode(diagonal),
            clues_diagonal,
            "your solution (left) did not match the expected clues (right)"
        );
    }

    #[test]
    fn _9_should_handle_long_consecutive_runs() {
        let long_runs: &[&[u8]] = &[
            &[1, 1, 1, 1, 1, 1, 1, 1, 0, 0],
            &[0, 0, 1, 1, 1, 1, 1, 1, 1, 1],
            &[1, 1, 0, 0, 0, 0, 0, 0, 1, 1],
            &[0, 0, 0, 1, 1, 1, 1, 1, 0, 0],
        ];

        let clues_long_runs: (Clues, Clues) = (
            vec![vec![1, 1], vec![1, 1], vec![2], vec![2, 1], vec![2, 1], vec![2, 1], vec![2, 1], vec![2, 1], vec![2], vec![2]],
            vec![vec![8], vec![8], vec![2, 2], vec![5]]
        );

        assert_eq!(
            encode(long_runs),
            clues_long_runs,
            "your solution (left) did not match the expected clues (right)"
        );
    }
}