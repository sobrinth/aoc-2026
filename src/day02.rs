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

pub fn part_2(_input: &str) -> i32 {
    0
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
    fn test_part_2() {
        let s = "obbvb";

        assert_eq!(part_2(s), 0);
    }
}
