use itertools::Itertools;

fn min_instructions(code: &[u8]) -> i32 {
    (1..=code.len())
        .find(|&len| {
            code.iter()
                .enumerate()
                .filter(|&(_, &colour)| colour != b'?')
                .map(|(i, &colour)| (i % len, colour))
                .unique()
                .map(|(slot, _)| slot)
                .all_unique()
        })
        .unwrap_or(0) as i32
}

pub fn part_1(input: &str) -> i32 {
    input
        .lines()
        .map(|line| min_instructions(line.trim().as_bytes()))
        .sum()
}

pub fn part_2(input: &str) -> i32 {
    let code = input
        .bytes()
        .filter(|c| !c.is_ascii_whitespace())
        .collect_vec();
    min_instructions(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_a() {
        let s = r"rgbrgbrgbr";

        assert_eq!(part_1(s), 3);
    }
    #[test]
    fn test_part_1_b() {
        let s = r"?rv";

        assert_eq!(part_1(s), 2);
    }
    #[test]
    fn test_part_1_c() {
        let s = r"o??v???y";

        assert_eq!(part_1(s), 5);
    }
    #[test]
    fn test_part_1_d() {
        let s = r"??bg?v??";

        assert_eq!(part_1(s), 4);
    }
    #[test]
    fn test_part_1_e() {
        let s = r"??b?????";

        assert_eq!(part_1(s), 1);
    }
    #[test]
    fn test_part_1_f() {
        let s = r"???";

        assert_eq!(part_1(s), 1);
    }
    #[test]
    fn test_part_1_full() {
        let s = r"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

        assert_eq!(part_1(s), 16);
    }
    #[test]
    fn test_part_2() {
        let s = r"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

        assert_eq!(part_2(s), 16);
    }
}
