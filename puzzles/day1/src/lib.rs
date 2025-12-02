use std::io::BufRead;

pub fn parse_rotations(buf: impl BufRead) -> Vec<i32> {
    buf.lines()
        .map(|line| {
            let line = line.unwrap();
            let sign = if line.starts_with('R') { 1 } else { -1 };
            line[1..].parse::<i32>().unwrap() * sign
        })
        .collect()
}

pub fn number_of_rotations_to_zero(rotations: &[i32]) -> u32 {
    rotations
        .iter()
        .fold((50u32, 0u32), |(mut dial_state, mut count), rotation| {
            dial_state = (dial_state as i32 + rotation).rem_euclid(100) as u32;
            if dial_state == 0 {
                count += 1
            }
            (dial_state, count)
        })
        .1
}

pub fn number_of_rotations_through_zero(rotations: &[i32]) -> u32 {
    rotations
        .iter()
        .fold((50u32, 0u32), |(dial_state, mut count), rotation| {
            let full_rotations = rotation / 100;
            count += full_rotations.unsigned_abs();
            let unwrapped_dial_state = dial_state as i32 + rotation - (100 * full_rotations);
            let new_dial_state = unwrapped_dial_state.rem_euclid(100) as u32;
            if !(0..100).contains(&unwrapped_dial_state) && dial_state != 0 || new_dial_state == 0 {
                count += 1;
            }
            eprintln!(
                "{} rotated by {} = {} ({} passes through 0)",
                dial_state, rotation, new_dial_state, count
            );
            (new_dial_state, count)
        })
        .1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_day1_example() {
        let rotations = &[-68, -30, 48, -5, 60, -55, -1, -99, 14, -82];
        eprintln!("{:?}", rotations);

        let to_zero = number_of_rotations_to_zero(rotations.as_slice());
        let through_zero = number_of_rotations_through_zero(rotations.as_slice());
        assert_eq!(
            to_zero, 3,
            "number of rotations to zero: {} (expected 3)",
            to_zero
        );
        assert_eq!(
            through_zero, 6,
            "number of rotations through zero: {} (expected 6)",
            through_zero
        );
    }

    #[test]
    fn test_day1() {
        let input_file = std::fs::read("input").unwrap();
        let rotations = parse_rotations(input_file.as_slice());
        eprintln!("{:?}", rotations);

        eprintln!(
            "Number of rotations to zero: {}",
            number_of_rotations_to_zero(rotations.as_slice())
        );
        eprintln!(
            "Number of rotations through zero: {}",
            number_of_rotations_through_zero(rotations.as_slice())
        );
    }
}
