struct Sudoku{
    data: Vec<Vec<u32>>,
}


impl Sudoku{

    fn is_valid(&self) -> bool {
       let n = self.data.len();

        if n == 0 {return false;}
        if !self.data.iter().all(|row| row.len() == n) || self.data[0].len() != self.data.len() {
            return false;
        }

        let block_size = (n as f64).sqrt() as usize; //zmieniamy na f64, bo usize nie ma .sqrt()
        if block_size * block_size != n {
            return false;
        }

        let mut col_masks = vec![0; n];
        let mut block_masks = vec![0; n];

        for (row_indx, line) in self.data.iter().enumerate() {
            let mut row_mask = 0;

            for (col_indx, &num) in line.iter().enumerate() {
                if num == 0 || num > n as u32 {
                    return false;
                }

                let bit = 1 << num;

                if row_mask & bit != 0 || col_masks[col_indx] & bit != 0 {
                    return false;
                }
                row_mask |= bit;
                col_masks[col_indx] |= bit;

                let block_id = (row_indx / block_size) * block_size + (col_indx / block_size);

                if block_masks[block_id] & bit != 0 {
                    return false;
                }
                block_masks[block_id] |= bit;
            }
        }

        true
    }
}

fn main() {
    // let good_sudoku_1 = Sudoku{
    //     data: vec![
    //         vec![7,8,4, 1,5,9, 3,2,6],
    //         vec![5,3,9, 6,7,2, 8,4,1],
    //         vec![6,1,2, 4,3,8, 7,5,9],
    //
    //         vec![9,2,8, 7,1,5, 4,6,3],
    //         vec![3,5,7, 8,4,6, 1,9,2],
    //         vec![4,6,1, 9,2,3, 5,8,7],
    //
    //         vec![8,7,6, 3,9,4, 2,1,5],
    //         vec![2,4,3, 5,6,1, 9,7,8],
    //         vec![1,9,5, 2,8,7, 6,3,4]
    //     ]};
    // println!("{}",good_sudoku_1.is_valid());

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_0(){
        let sud = vec![vec![0]];
        assert_eq!(Sudoku{data: sud}.is_valid(), false);
    }
    #[test]
    fn test_1(){
        let good_sudoku_1 = Sudoku{
            data: vec![
                vec![7,8,4, 1,5,9, 3,2,6],
                vec![5,3,9, 6,7,2, 8,4,1],
                vec![6,1,2, 4,3,8, 7,5,9],

                vec![9,2,8, 7,1,5, 4,6,3],
                vec![3,5,7, 8,4,6, 1,9,2],
                vec![4,6,1, 9,2,3, 5,8,7],

                vec![8,7,6, 3,9,4, 2,1,5],
                vec![2,4,3, 5,6,1, 9,7,8],
                vec![1,9,5, 2,8,7, 6,3,4]
            ]
        };
        assert!(good_sudoku_1.is_valid());
    }
    #[test]
    fn test_2(){
        let good_sudoku_2 = Sudoku{
            data: vec![
                vec![1, 4,  2, 3],
                vec![3, 2,  4, 1],

                vec![4, 1,  3, 2],
                vec![2, 3,  1, 4],
            ]
        };
        assert!(good_sudoku_2.is_valid());
    }
    #[test]
    fn test_3(){
        let bad_sudoku_1 = Sudoku{
            data: vec![
                vec![1,2,3, 4,5,6, 7,8,9],
                vec![1,2,3, 4,5,6, 7,8,9],
                vec![1,2,3, 4,5,6, 7,8,9],

                vec![1,2,3, 4,5,6, 7,8,9],
                vec![1,2,3, 4,5,6, 7,8,9],
                vec![1,2,3, 4,5,6, 7,8,9],

                vec![1,2,3, 4,5,6, 7,8,9],
                vec![1,2,3, 4,5,6, 7,8,9],
                vec![1,2,3, 4,5,6, 7,8,9],
            ]
        };

        assert!(bad_sudoku_1.is_valid());
    }
    #[test]
    fn test_4(){
        let bad_sudoku_2 = Sudoku{
            data: vec![
                vec![1,2,3,4,5],
                vec![1,2,3,4],
                vec![1,2,3,4],
                vec![1],
            ]
        };
        
        assert!(bad_sudoku_2.is_valid());
    }
}