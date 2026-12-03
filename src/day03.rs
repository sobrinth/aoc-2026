use itertools::Itertools;

pub fn part_1(input: &str) -> i32 {
    let grid = input.lines().map(str::as_bytes).collect_vec();
    let is_tree = |x: usize, y: usize| grid.get(y).and_then(|row| row.get(x)) == Some(&b'#');

    grid.iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .positions(|&c| c == b'#')
                .array_combinations()
                .filter(|&[x1, x2]| is_tree(x1, y + x2 - x1) && is_tree(x2, y + x2 - x1))
                .count() as i32
        })
        .sum()
}

pub fn part_2(_input: &str) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_c1() {
        let s = r"#...#
.....
.....
.....
#...#";

        assert_eq!(part_1(s), 1);
    }
    #[test]
    fn test_part_1_c2() {
        let s = r".#..#
.....
.....
.#..#
.....";

        assert_eq!(part_1(s), 1);
    }
    #[test]
    fn test_part_1_c3() {
        let s = r".....
.....
.##..
.##..
.....";

        assert_eq!(part_1(s), 1);
    }
    #[test]
    fn test_part_1_c4() {
        let s = r"#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(part_1(s), 1);
    }
    #[test]
    fn test_part_1_c5() {
        let s = r"#..#
.##.
.##.
#..#";

        assert_eq!(part_1(s), 2);
    }
    #[test]
    fn test_part_1_c6() {
        let s = r"#...#
.....
..#.#
.....
#.#.#";

        assert_eq!(part_1(s), 2);
    }
    #[test]
    fn test_part_1_c7() {
        let s = r"#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

        assert_eq!(part_1(s), 2);
    }
    #[test]
    fn test_part_1_c8() {
        let s = r".##..
.##.#
.....
#.##.
..##.";

        assert_eq!(part_1(s), 2);
    }
    #[test]
    fn test_part_1_c9() {
        let s = r"#.#.#
.....
#.#.#
.....
#.#.#";

        assert_eq!(part_1(s), 5);
    }
    #[test]
    fn test_part_1_c10() {
        let s = r"#####
#####
#####
#####
#####";

        assert_eq!(part_1(s), 30);
    }
}
