use std::collections::HashMap;

fn stock_list(list_art: Vec<&str>, list_cat: Vec<&str>) -> String {
    if list_art.len() == 0 || list_cat.len() == 0 {
        return String::new();
    }
    let mut hashmap :HashMap<char , i32> = list_cat.iter().map(|c | (c.chars().next().unwrap(),0)).collect();
    list_art.iter().for_each(|a| {
        let ch= a.chars().nth(0).unwrap();
        let amount = a.split(' ').nth(1).unwrap().parse().unwrap();
        hashmap.entry(ch).and_modify(|e| *e += amount).or_insert(amount);
    });
    list_cat.iter().map(|c| {
            let ch = c.chars().next().unwrap();
            format!("({} : {})", ch, hashmap.get(&ch).unwrap())
        })
        .collect::<Vec<_>>()
        .join(" - ")
}


fn main() {
    println!("Hello, world!");
    let mut b = vec![];
    let mut c = vec!["B", "R", "D", "X"];
    println!("{}",stock_list(b,c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dotest(list_art: Vec<&str>, list_cat: Vec<&str>, exp: &str) -> () {
        println!("list_art: {:?};", list_art);
        println!("list_cat: {:?};", list_cat);
        let ans = stock_list(list_art, list_cat);
        println!("actual:\n{:?};", ans);
        println!("expect:\n{:?};", exp);
        println!("{};", ans == exp);
        assert_eq!(ans, exp);
        println!("{};", "-");
    }

    #[test]
    fn basic_tests() {
        let b = vec!["BBAR 150", "CDXE 515", "BKWR 250", "BTSQ 890", "DRTY 600"];
        let c = vec!["A", "B", "C", "D"];
        dotest(b, c, "(A : 0) - (B : 1290) - (C : 515) - (D : 600)");
    }

    #[test]
    fn another_test(){
        let b = vec!["ABAR 200", "CDXE 500", "BKWR 250", "BTSQ 890", "DRTY 600"];
        let c = vec!["A", "B"];
        dotest(b, c, "(A : 200) - (B : 1140)");
    }

    #[test]
    fn whatever_test(){
        let b = vec![];
        let c = vec!["B", "R", "D", "X"];
        dotest(b,c,"")
    }

    #[test]
    fn etst(){
        let b = vec!["ROXANNE 102", "RHODODE 123", "BKWRKAA 125", "BTSQZFG 239", "DRTYMKH 060"];
        let c = vec!["B", "R", "D", "X"];
        dotest(b,c, "(B : 364) - (R : 225) - (D : 60) - (X : 0)")
    }
    
    #[test]
    fn tset() {
        let b = vec!["CBART 20", "CDXEF 50", "BKWRK 25", "BTSQZ 89", "DRTYM 60"];
        let c = vec!["A", "B", "C", "W"];
        dotest (b,c,"(A : 0) - (B : 114) - (C : 70) - (W : 0)")
    }
}