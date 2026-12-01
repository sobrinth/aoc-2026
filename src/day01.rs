use itertools::Itertools;

pub fn part_1(input: &str) -> i32 {
    input
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .counts()
        .iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .map(|x| x.0)
        .take(3)
        .product()
}

pub fn part_2(input: &str) -> i32 {
    input
        .lines()
        .map(|line| line.parse::<i32>().unwrap())
        .counts()
        .iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .map(|x| x.0)
        .tail(3)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let s = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

        assert_eq!(part_1(s), 186276);
    }
    #[test]
    fn test_part_2() {
        let s = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

        assert_eq!(part_2(s), 193050);
    }
}
