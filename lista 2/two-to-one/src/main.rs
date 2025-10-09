fn longest(a1: &str, a2: &str) -> String {
    let mut chars: Vec<char> = [a1, a2].concat().chars().collect(); //zamiast concat mozna format!({}{},a1,a2)
    chars.sort_unstable();
    chars.dedup();
    chars.into_iter().collect()
}
//mozna tez wrzucic wszystko do BTreeSet'a, ktory zaimplementowany jest jako binary search tree, a z racji Set nie ma powtórek
fn main() {
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_longest1() {
        assert_eq!(longest("aretheyhere", "yestheyarehere"), "aehrsty");
    }
    #[test]
    fn test_longest2() {
        assert_eq!(longest("loopingisfunbutdangerous", "lessdangerousthancoding"), "abcdefghilnoprstu");
    }
    #[test]
    fn test_longest3() {
        assert_eq!(longest("inmanylanguages", "theresapairoffunctions"), "acefghilmnoprstuy");
    }
    #[test]
    fn test_longest4() {
        assert_eq!(longest("", "abc"), "abc");
        assert_eq!(longest("abc", ""), "abc");

    }
    #[test]
    fn test_longest5() {
        assert_eq!(longest("abcabc", "abcabc"), "abc");
    }
}
