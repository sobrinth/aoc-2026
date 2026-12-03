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

pub fn part_2(input: &str) -> i32 {
    let grid = input.lines().map(str::as_bytes).collect_vec();
    let is_tree = |x: isize, y: isize| {
        x >= 0
            && y >= 0
            && grid.get(y as usize).and_then(|row| row.get(x as usize)) == Some(&b'#')
    };

    let squares = grid
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .positions(|&c| c == b'#')
                .map(move |x| (x as isize, y as isize))
        })
        .array_combinations()
        .filter(|&[(ax, ay), (bx, by)]| {
            let (dx, dy) = (bx - ax, by - ay);
            is_tree(ax - dy, ay + dx) && is_tree(bx - dy, by + dx)
        })
        .count();

    squares as i32 / 2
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
    #[test]
    fn test_part_2_c1() {
        let s = r"#...#
.....
.....
.....
#...#";

        assert_eq!(part_2(s), 1);
    }
    #[test]
    fn test_part_2_c2() {
        let s = r".#...
....#
.....
#....
...#.";

        assert_eq!(part_2(s), 1);
    }
    #[test]
    fn test_part_2_c3() {
        let s = r"..#..
.....
#...#
.....
..#..";

        assert_eq!(part_2(s), 1);
    }
    #[test]
    fn test_part_2_c4() {
        let s = r"....#..
.......
#......
.......
......#
.......
..#....";

        assert_eq!(part_2(s), 1);
    }
    #[test]
    fn test_part_2_c5() {
        let s = r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        assert_eq!(part_2(s), 6);
    }
    #[test]
    fn test_part_2_c6() {
        let s = r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

        assert_eq!(part_2(s), 6);
    }
    #[test]
    fn test_part_2_c7() {
        let s = r"#.###
.##.#
##.##
.#.#.
.##.#";

        assert_eq!(part_2(s), 5);
    }
    #[test]
    fn test_part_2_c8() {
        let s = r"#######
#######
#######
#######
#######
#######
#######";

        assert_eq!(part_2(s), 196);
    }
}
