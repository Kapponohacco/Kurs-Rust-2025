fn count_red_beads(n: u32) -> u32 {
    if n < 2 {0} else {(n - 1) * 2 }
    //n.saturating_sub(2)
}
/*
fn count_red_beads(n: u32) -> u32 {
    match n {
        0 | 1 => 0,     <-- mozemy dac 0|1 zamiast x if x <= 1, bo n jest u32
        _ => (n-1)*2
    }
}
 */

fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn count_red_beads1() {
        assert_eq!(count_red_beads(0), 0);
    }
    #[test]
    fn count_red_beads2() {
        assert_eq!(count_red_beads(1), 0, "count_red_beads(1)");
    }
    #[test]
    fn count_red_beads3() {
        assert_eq!(count_red_beads(3), 4, "count_red_beads(3)");
    }
    #[test]
    fn count_red_beads4() {
        assert_eq!(count_red_beads(5), 8, "count_red_beads(5)");
    }
    #[test]
    fn count_red_beads5() {
        assert_eq!(count_red_beads(102), 202, "count_red_beads(6)");
    }
}