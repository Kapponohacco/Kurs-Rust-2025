use md5;

pub fn crack(hash: &str) -> String {
    (0..=99999).map(|pin| format!("{pin:05}"))
        .find(|pin| {format!("{:x}",md5::compute(pin)) == hash}).unwrap()
}

fn main() {
    println!("Hello, world!");

    println!("{:x}",md5::compute("73486"));
}


#[cfg(test)]
mod sample_tests {
    use super::crack;

    #[test]
    fn easy_pin() {
        assert_eq!(crack("827ccb0eea8a706c4c34a16891f84e7b"), "12345");
    }
    #[test]
    fn harder_pin() {
        assert_eq!(crack("86aa400b65433b608a9db30070ec60cd"), "00078");
    }

    #[test]
    fn five_fives() {
        assert_eq!(crack("c5fe25896e49ddfe996db7508cf00534"),"55555")
    }
    #[test]
    fn whatever() {
        assert_eq!(crack("c37bf859faf392800d739a41fe5af151"),"98765")
    }
    #[test]
    fn whatever2() {
        assert_eq!(crack("0b30b386ebba955fe3fdce3098e2c63e"),"73486")
    }
}