use std::ops::RangeInclusive;

struct IdRange {
    pub min: u64,
    pub max: u64,
}
impl IdRange {
    pub fn from_str(str: impl Into<String>) -> anyhow::Result<Self> {
        let str = str.into();
        let split: Vec<&str> = str.split("-").collect();
        if split.len() != 2 {
            return Err(anyhow::anyhow!("Invalid input string."));
        }

        let min = u64::from_str_radix(split[0], 10)?;
        let max = u64::from_str_radix(split[1], 10)?;

        Ok(Self {
            min,
            max,
        })
    }
}

pub fn puzzle_1(input: &[&str]) -> String {
    let ranges: Vec<IdRange> = input[0].split(",").map(|s| IdRange::from_str(s).expect("Input error!")).collect();
    let mut acc: u64 = 0;

    for range in ranges {
        let min_digits = digits(range.min);
        let max_digits = digits(range.max);

        // Optimization - skip if guaranteed no pairs
        if min_digits == max_digits && min_digits % 2 != 0 {
            continue;
        }

        // Optimization - if no pairs in minimum, push range up to start of pairs
        let min = if min_digits % 2 != 0 {
            10u64.pow(min_digits)
        } else {
            range.min
        };

        // Optimization - if no pairs in maximum, pull range down to end of pairs
        let max = if max_digits % 2 != 0 {
            10u64.pow(max_digits - 1) - 1
        } else {
            range.max
        };

        // Safety - check we haven't exceeded original range
        if min > range.max || max < range.min {
            continue;
        }

        // Reaffirm min and max digits
        let min_digits = digits(min);
        let max_digits = digits(max);

        let range = min..=max;
        
        for n in min_digits..=max_digits {
            // Skip any n that are odd, as there will be no invalid IDs
            if n % 2 != 0 {
                continue;
            }

            let max_i = 10u64.pow(n / 2) - 1;
            for i in 0..=max_i {
                let repeated = repeat(i, 2);
                if range.contains(&repeated) {
                    acc += repeated;
                }
            }
        }
    }

    acc.to_string()
}

pub fn puzzle_2(input: &[&str]) -> String {
    let ranges: Vec<IdRange> = input[0].split(",").map(|s| IdRange::from_str(s).expect("Input error!")).collect();
    let mut acc: u64 = 0;

    for range in ranges {
        
        for i in range.min..=range.max {
            let i_str = i.to_string();
            let i_str_len = i_str.len();

            for j in 1..=(i_str_len / 2) {
                if i_str_len % j != 0 {
                    continue;
                }

                let j_str = i_str[0..j].repeat(i_str_len / j);
                if i_str == j_str {
                    acc += i;
                    break;
                }
            }
        }
    }

    acc.to_string()
}

fn digits(value: u64) -> u32 {
    value.checked_ilog10().unwrap_or(0) + 1
}

fn repeat(base: u64, times: u64) -> u64 {
    if times == 0 {
        return 0;
    }

    let base_digits = digits(base);

    let mut value = base;

    let base_mul = 10u64.pow(base_digits);
    let mut mul = base_mul;
    for _ in 1..times {
        value += base * mul;
        mul *= base_mul;
    }

    value
}

#[cfg(test)]
mod test {
    use crate::day_2::repeat;

    #[test]
    fn test_repeat() {
        assert_eq!(repeat(5, 5), 55555);
    }
}