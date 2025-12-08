advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    const DIAL_LEN: u64 = 100;
    const START: u64 = 50;

    let mut zero_count: u64 = 0;
    let mut dial: u64 = START;
    for line in input.lines() {
        let mut chars = line.chars();
        let direction: char = chars.next()?;
        let amount: u64 = chars.as_str().parse().ok()?;

        match direction {
            'L' => {
                dial += DIAL_LEN - (amount % DIAL_LEN)
            }
            'R' => { dial += amount }
            _ => return None,
        }

        if dial >= DIAL_LEN {
            dial %= DIAL_LEN;
        }

        if dial == 0 {
            zero_count += 1
        }

    }

    Some(zero_count)
}


pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
