
fn printer_error(s: &str) -> String {
    let errors = s.chars().filter(|&x| {x > 'm'}).count().to_string();
    errors + "/" + &s.len().to_string()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn printer_error_test1() {
        assert_eq!(printer_error("aaabbbbmmmmm"), "0/12");
    }
    #[test]
    fn printer_error_test2() {
        assert_eq!(printer_error("nopqrstuvwxyz"), "13/13");
    }
    #[test]
    fn printer_error_test3() {
        assert_eq!(printer_error("aaabbbcccxyz"),"3/12")
    }
    #[test]
    fn printer_error_test4() {
        assert_eq!(printer_error(""),"0/0")
    }
    #[test]
    fn printer_error_test5() {
        assert_eq!(printer_error("nma"),"1/3")
    }
}