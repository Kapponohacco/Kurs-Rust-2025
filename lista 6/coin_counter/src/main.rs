fn coin_combo(mut cents: u64) -> [u64; 4] {
    let nominals = [1,5,10,25];
    let mut res = [0,0,0,0];

    for n in (0..nominals.len()).rev() {
        res[n] = cents/nominals[n];
        cents %= nominals[n];
    }
    res
}


fn main() {
    println!("Hello, world!");
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peenies() {
        assert_eq!(coin_combo(1), [1, 0, 0, 0], "takes 1 and returns, 1 penny");

        assert_eq!(coin_combo(2), [2, 0, 0, 0], "takes 2 and returns, 2 penny.");
    }
    #[test]
    fn nickels() {
        assert_eq!(
            coin_combo(5),
            [0, 1, 0, 0],
            "takes 5 and returns, 1 nickel."
        );
    }
    #[test]
    fn both() {
        assert_eq!(
            coin_combo(6),
            [1, 1, 0, 0],
            "takes 6 and returns, 1 penny, 1 nickel."
        );
    }
    #[test]
    fn dimes() {
        assert_eq!(
            coin_combo(10),
            [0, 0, 1, 0],
            "takes 10 and returns, 1 dime."
        );
    }
    #[test]
    fn combos() {
        assert_eq!(
            coin_combo(11),
            [1, 0, 1, 0],
            "takes 11 and returns, 1 dime, 1 penny."
        );

        assert_eq!(
            coin_combo(15),
            [0, 1, 1, 0],
            "takes 15 and returns, 1 dime, 1 nickel."
        );

        assert_eq!(
            coin_combo(17),
            [2, 1, 1, 0],
            "takes 17 and returns, 1 dime, 1 nickel, 2 penny."
        );
    }
    #[test]
    fn quarters() {
        assert_eq!(
            coin_combo(25),
            [0, 0, 0, 1],
            "takes 25 and returns, 1 quarter."
        );
    }
    #[test]
    fn others() {
        assert_eq!(
            coin_combo(30),
            [0, 1, 0, 1],
            "takes 30 and returns, 1 quarter, 1 nickel."
        );

        assert_eq!(
            coin_combo(36),
            [1, 0, 1, 1],
            "takes 36 and returns, 1 quarter, 1 dime, 1 penny."
        );

        assert_eq!(
            coin_combo(43),
            [3, 1, 1, 1],
            "takes 43 and returns, 1 quarter, 1 dime, 1 nickel, 3 pennies."
        );
    }
}