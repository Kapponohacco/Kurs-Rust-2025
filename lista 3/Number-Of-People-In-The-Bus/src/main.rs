fn number(bus_stops:&[(i32,i32)]) -> i32 {
    bus_stops.iter().map(|(get_on,get_off)| get_on-get_off).sum()
}

fn main() {
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        let bus_stops = vec![(10, 0), (3, 5), (5, 8)];
        assert_eq!(number(&bus_stops), 5);
    }

    #[test]
    fn test_empty_bus_stops() {
        let bus_stops: Vec<(i32, i32)> = vec![];
        assert_eq!(number(&bus_stops), 0);
    }

    #[test]
    fn test_all_get_off_immediately() {
        let bus_stops = vec![(10, 10), (5, 5), (3, 3)];
        assert_eq!(number(&bus_stops), 0);
    }

    #[test]
    fn test_increasing() {
        let bus_stops = vec![(3, 0), (5, 0), (10, 0)];
        assert_eq!(number(&bus_stops), 18);
    }

    
    #[test]
    fn test_bus_empty() {
        let bus_stops = vec![(5, 0), (3, 2), (4, 10)];
        assert_eq!(number(&bus_stops), 0);
    }

    #[test]
    fn test_large() {
        let bus_stops = vec![(1000000, 500000), (250000, 100000)];
        assert_eq!(number(&bus_stops), 650000);
    }
    
    #[test]
    fn test7() {
        let bus_stops = vec![(10, 0), (5, 2)];
        assert_eq!(number(&bus_stops), 13);
    }
    
    #[test]
    fn test8() {
        let bus_stops = vec![(10, 2), (5, 8), (3, 1)];
        assert_eq!(number(&bus_stops), 7);
    }
    
    #[test]
    fn test9() {
        let bus_stops = vec![(3, 0), (9, 1), (4, 10), (12, 2), (6, 1), (7, 10)];
        assert_eq!(number(&bus_stops), 17);
    }

    #[test]
    fn test10() {
        let bus_stops = vec![(15, 0), (10, 5), (5, 5), (20, 10), (0, 10)];
        assert_eq!(number(&bus_stops), 20);
    }
}