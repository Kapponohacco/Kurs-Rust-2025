use std::collections::HashSet;

struct Robot{
    cur_dir: isize,
    x: isize,
    y: isize,
    visited: HashSet<(isize, isize)>
}

impl Robot{
    fn new() -> Robot{
        let mut hash = HashSet::new();
        hash.insert((0,0));
        Robot{
            cur_dir: 0,//0 -> prawo , 1 -> w góre, 2 -> lewo, 3-> w dół
            x: 0,
            y: 0,
            visited: hash
        }
    }

    fn moving(&mut self,dir: char, n:isize){
        match dir{
            'F' => match self.cur_dir{
                0 => {for i in(self.x+1)..=(self.x+n){self.visited.insert((i,self.y));} self.x += n},
                1 => {for i in (self.y+1)..=(self.y+n){ self.visited.insert((self.x,i));} self.y += n},
                2 => {for i in (self.x-n)..=(self.x-1){ self.visited.insert((i,self.y));} self.x -= n},
                3 => {for i in (self.y-n)..=(self.y-1){ self.visited.insert((self.x,i));} self.y -= n},
                a => eprintln!("how did you even get here? {}",a),
            }
            'L' =>{
                self.cur_dir = (self.cur_dir + n) % 4;
            }
            'R' =>{
                self.cur_dir = (self.cur_dir + 4 - (n % 4)) % 4;
            }
            _ => {eprintln!("seriously?")}
        }
    }

    fn draw_path(&self) -> String{
        let mut path = "".to_string();
        let min_x = self.visited.iter().map(|(x, _)| *x).min().unwrap();
        let max_x = self.visited.iter().map(|(x, _)| *x).max().unwrap();
        let min_y = self.visited.iter().map(|(_, y)| *y).min().unwrap();
        let max_y = self.visited.iter().map(|(_, y)| *y).max().unwrap();
        for i in (min_y..=max_y).rev(){
            for j in min_x..=max_x{
                if self.visited.contains(&(j,i)){
                    path.push('*');
                }
                else{
                    path.push(' ');
                }
            }
            path.push_str("\r\n");
        }
        path.pop();
        path.pop();
        path
    }
}

fn execute(code: &str) -> String {
    let mut robot = Robot::new();
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let command = chars[i];
        i += 1;

        let mut num_str = String::new();
        while i < chars.len() && chars[i].is_ascii_digit() {
            num_str.push(chars[i]);
            i += 1;
        }

        let count = if num_str.is_empty() {
            1
        } else {
            num_str.parse::<isize>().unwrap_or(1)
        };
        robot.moving(command, count)
    }
    robot.draw_path()
}

fn main() {
    println!("{}",execute("F3RF2RF4LF"))
}

#[cfg(test)]
macro_rules! expect_equal {
  ($actual:expr, $expected:expr $(,)*) => {{
    let actual = $actual;
    let expected = $expected;
    assert_eq!(actual, expected, "\ngot:\n{}\n\nexpected:\n{}\n", actual, expected);
  }};
}

#[cfg(test)]
mod tests {
    use super::execute;
    #[test]
    fn examples_in_description1() {
        expect_equal!(execute(""), "*");
    }
    #[test]
    fn examples_in_description2() {
        expect_equal!(execute("FFFFF"), "******");
    }
    #[test]
    fn examples_in_description3() {
        expect_equal!(
    execute("FFFFFLFFFFFLFFFFFLFFFFFL"),
    "******\r\n*    *\r\n*    *\r\n*    *\r\n*    *\r\n******",)
    }
    #[test]
    fn examples_in_description4() {
        expect_equal!(
    execute("LFFFFFRFFFRFFFRFFFFFFF"),
    "    ****\r\n    *  *\r\n    *  *\r\n********\r\n    *   \r\n    *   ",
  );
    }
    #[test]
    fn examples_in_description5() {
        expect_equal!(
    execute("LF5RF3RF3RF7"),
    "    ****\r\n    *  *\r\n    *  *\r\n********\r\n    *   \r\n    *   ",
  );
    }

}