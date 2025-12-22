fn part_list(arr: Vec<&str>) -> String {
    (1..arr.len()).map(|i| format!("({}, {})",arr[..i].join(" "),arr[i..].join(" "))).collect()
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dotest(arr: Vec<&str>, exp: &str) -> () {
        println!("arr: {:?}", arr);
        let ans = part_list(arr);
        println!("actual:\n{}", ans);
        println!("expect:\n{}", exp);
        println!("{}", ans == exp);
        assert_eq!(ans, exp);
        println!("{}", "-");
    }

    #[test]
    fn basis_tests1() {
        dotest(vec!["I", "wish", "I", "hadn't", "come"],
               "(I, wish I hadn't come)(I wish, I hadn't come)(I wish I, hadn't come)(I wish I hadn't, come)");

    }
    #[test]
    fn basis_tests2() {
        dotest(vec!["cdIw", "tzIy", "xDu", "rThG"],
               "(cdIw, tzIy xDu rThG)(cdIw tzIy, xDu rThG)(cdIw tzIy xDu, rThG)");

    }
    #[test]
    fn basis_tests3() {
        dotest(vec![], "");
    }
    #[test]
    fn basis_tests4() {
        dotest(vec!["Hello"], "");
    }
    #[test]
    fn basis_tests5() {
        dotest(vec!["Hello", "World"], "(Hello, World)");
    }
}