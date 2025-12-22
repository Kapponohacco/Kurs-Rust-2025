struct Cipher {
    basic_alphabet: String,
    cipher_alphabet: String
}

impl Cipher {
    fn new(map1: &str, map2: &str) -> Cipher {
        Self{
            basic_alphabet: map1.to_string(),
            cipher_alphabet: map2.to_string()
        }
    }

    fn encode(&self, string: &str) -> String {
        string.chars().map(|ch| match self.basic_alphabet.find(ch).unwrap_or(usize::MAX) {
            usize::MAX => ch,
            i => self.cipher_alphabet.chars().nth(i).unwrap()
        }).collect()
    }

    fn decode(&self, string: &str) -> String {
        string.chars().map(|ch| match self.cipher_alphabet.find(ch).unwrap_or(usize::MAX) {
            usize::MAX => ch,
            i => self.basic_alphabet.chars().nth(i).unwrap()
        }).collect()
    }
}

fn main() {
    let basic_alphabet = "abcdefghijklmnopqrstuvwxyz";
    let cipher_alphabet ="etaoinshrdlucmfwypvbgkjqxz";
    let cipher = Cipher::new(basic_alphabet, cipher_alphabet);

    println!("{}", cipher.encode("i want to bash my head in with a brick"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_encode() {
        let basic_alphabet = "abcdefghijklmnopqrstuvwxyz";
        let cipher_alphabet ="etaoinshrdlucmfwypvbgkjqxz";
        let cipher = Cipher::new(basic_alphabet, cipher_alphabet);

        assert_eq!(cipher.encode("hello"), "hiuuf");
    }

    #[test]
    fn test_basic_decode() {
        let basic_alphabet = "abcdefghijklmnopqrstuvwxyz";
        let cipher_alphabet ="etaoinshrdlucmfwypvbgkjqxz";
        let cipher = Cipher::new(basic_alphabet, cipher_alphabet);

        assert_eq!(cipher.decode("hiuuf"), "hello");
    }

    #[test]
    fn test_encode_with_spaces() {
        let cipher = Cipher::new("abcdefghijklmnopqrstuvwxyz", "etaoinshrdlucmfwypvbgkjqxz");
        let message = "hello world";
        let expected = "hiuuf jfpuo";
        assert_eq!(cipher.encode(message), expected);
    }

    #[test]
    fn test_decode_with_spaces() {
        let cipher = Cipher::new("abcdefghijklmnopqrstuvwxyz", "etaoinshrdlucmfwypvbgkjqxz");
        let encoded = "hiuuf jfpuo";
        assert_eq!(cipher.decode(encoded), "hello world");
    }

    #[test]
    fn test_encode_with_special_characters() {
        let cipher = Cipher::new("abcdefghijklmnopqrstuvwxyz", "etaoinshrdlucmfwypvbgkjqxz");
        let message = "hello, world!";
        let expected = "hiuuf, jfpuo!";
        assert_eq!(cipher.encode(message), expected);
    }

    #[test]
    fn test_decode_with_special_characters() {
        let cipher = Cipher::new("abcdefghijklmnopqrstuvwxyz", "etaoinshrdlucmfwypvbgkjqxz");
        let encoded = "hiuuf, jfpuo!";
        assert_eq!(cipher.decode(encoded), "hello, world!");
    }

    #[test]
    fn test_encode_mixed_case() {
        let cipher = Cipher::new("abcdefghijklmnopqrstuvwxyz", "etaoinshrdlucmfwypvbgkjqxz");
        let message = "HelloWorld";
        let expected = "HiuufWfpuo";
        assert_eq!(cipher.encode(message), expected);
    }

    #[test]
    fn test_decode_mixed_case() {
        let cipher = Cipher::new("abcdefghijklmnopqrstuvwxyz", "etaoinshrdlucmfwypvbgkjqxz");
        let encoded = "Hiuuf Jfpuo";
        assert_eq!(cipher.decode(encoded), "Hello Jorld");
    }

    #[test]
    fn test_encode_long_message() {
        let cipher = Cipher::new("abcdefghijklmnopqrstuvwxyz", "etaoinshrdlucmfwypvbgkjqxz");
        let message = "i want to bash my head in with a brick";
        let expected = "r jemb bf tevh cx hieo rm jrbh e tpral";
        assert_eq!(cipher.encode(message), expected);
    }

    #[test]
    fn test_decode_long_message() {
        let cipher = Cipher::new("abcdefghijklmnopqrstuvwxyz", "etaoinshrdlucmfwypvbgkjqxz");
        let message = "i want to bash my head in with a brick";
        let encoded = "r jemb bf tevh cx hieo rm jrbh e tpral";
        assert_eq!(cipher.decode(encoded), message);
    }
}
