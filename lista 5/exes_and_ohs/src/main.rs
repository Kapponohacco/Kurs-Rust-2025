
fn xo(s: &str) -> bool {
    let sum = s.chars().fold(0,|acc,c| match c {
        'x' | 'X' => acc +1,
        'o' | 'O' => acc - 1,
        _ => acc,
    });
    sum == 0
}

fn main() {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only_x_and_o(){
        assert_eq!(xo("xooxx"), false);
    }

    #[test]
    fn test_uppercase(){
        assert_eq!(xo("xOoXx"), false);
        assert_eq!(xo("XOOX"), true);
    }

    #[test]
    fn test_no_x_no_o(){
        assert_eq!(xo("uggfigysafgu"), true);
    }
    #[test]
    fn test_whitespace(){
        assert_eq!(xo(""), true);
    }
    #[test]
    fn test_whitespace2(){
        assert_eq!(xo("xo ox _!X"), false);
    }
}
