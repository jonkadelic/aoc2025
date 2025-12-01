pub fn puzzle_1(input: &[&str]) -> String {
    let mut zero_counter: usize = 0;
    let mut safe_position: i32 = 50;

    for line in input {
        let number = i32::from_str_radix(&line[1..], 10).unwrap();
        if line.starts_with("L") {
            safe_position = (safe_position - number).rem_euclid(100);
        } else {
            safe_position = (safe_position + number).rem_euclid(100);
        }

        if safe_position == 0 {
            zero_counter += 1;
        }
    }

    zero_counter.to_string()
}

pub fn puzzle_2(input: &[&str]) -> String {
    let mut zero_counter: usize = 0;
    let mut safe_position: i32 = 50;

    for line in input {
        let number = i32::from_str_radix(&line[1..], 10).unwrap();
        let sub = line.starts_with("L");
        let mut n = number;

        // cba to do this properly
        while n > 0 {
            if sub {
                safe_position = (safe_position - 1).rem_euclid(100);
            } else {
                safe_position = (safe_position + 1).rem_euclid(100);
            }

            n -= 1;
            if safe_position == 0 {
                zero_counter += 1;
            }
        }
    }

    zero_counter.to_string()
}
