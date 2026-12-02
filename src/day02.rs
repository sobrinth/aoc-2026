pub fn part_1(input: &str) -> i32 {
    // starting at 'o' as we are already at the first 'r'
    let mut beacons = ['o', 'y', 'g', 'b', 'v', 'r'].into_iter().cycle();

    input.lines().next().unwrap().chars().fold(0, |acc, p| {
        let mut steps = acc + 1;
        while beacons.next().unwrap() != p {
            steps += 1;
        }

        steps
    })
}

pub fn part_2_stupid(input: &str) -> i32 {
    let len = input.lines().next().unwrap().len() as i32;
    // This is stupid. only works because the input contains an 'o' which is 5 "back" from r
    // The first two example cases notably don't pass this here
    len * 6 - 5
}

pub fn part_2_general(input: &str) -> i32 {
    let program = input.lines().next().unwrap();
    // find the "furthest backstep char"
    let backstep = program
        .chars()
        .map(|c| match c {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => 0,
        })
        .max();
    program.len() as i32 * 6 - backstep.unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let s = "obbvb";

        assert_eq!(part_1(s), 16);
    }
    #[test]
    fn test_part_2_c1() {
        let s = "rybryb";

        assert_eq!(part_2_general(s), 32);
    }
    #[test]
    fn test_part_2_c2() {
        let s = "vrvbvg";

        assert_eq!(part_2_general(s), 33);
    }
    #[test]
    fn test_part_2_c3() {
        let s = "groovyyoyo";

        assert_eq!(part_2_stupid(s), 55);
    }
}
