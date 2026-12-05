use std::fs::read_to_string;

pub fn day4() -> anyhow::Result<String> {
    let input = read_to_string("inputs/day4.txt")?;
    let input = read_input(&input);
    let result_part_1 = day4_solve(&input)?;

    let input_part_2 = vec![input.concat()];

    let result_part_2 = day4_solve(&input_part_2)?;

    Ok(format!("Part 1: {result_part_1}\nPart 2: {result_part_2}"))
}

fn day4_solve(input: &Vec<Vec<char>>) -> anyhow::Result<usize> {
    let mut instructions = 0;

    for barcode in input {
        // search through all possible sequence lengths
        for seq_len in 1..=barcode.len() {
            let mut is_valid_sequence = true;
            let mut sequence: Vec<char> = vec!['?'; seq_len];

            // go through all positions in sequence length
            'check: for (idx, seq_item) in sequence.iter_mut().enumerate().take(seq_len) {
                let mut pos = idx;

                // validate char in index
                while pos < barcode.len() {
                    if *seq_item == '?' {
                        match barcode[pos] {
                            '?' => (),
                            c => *seq_item = c,
                        }
                    } else {
                        match barcode[pos] {
                            '?' => (),
                            c => {
                                if *seq_item != c {
                                    is_valid_sequence = false;
                                    break 'check;
                                }
                            }
                        }
                    }

                    pos += seq_len;
                }
            }

            if is_valid_sequence {
                instructions += seq_len;
                break;
            }
        }
    }

    Ok(instructions)
}

fn read_input(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_handle_example() {
        let input: Vec<Vec<char>> = vec![
            "rgbrgbrgbr",
            "?rv",
            "o??v???y",
            "??bg?v??",
            "??b?????",
            "???",
        ]
        .into_iter()
        .map(|s| s.chars().collect())
        .collect();

        let result = day4_solve(&input).unwrap();
        assert_eq!(result, 16);
    }

    #[test]
    fn should_handle_long_input() {
        let input: Vec<Vec<char>> = vec![
            "rro??", "?g", "?g???", "??r?????", "??g?", "??", "yy?v?o", "???v", "b?g??",
            "?y??v?or", "????r?o", "??", "?????", "?r??v?r",
        ]
        .into_iter()
        .map(|s| s.chars().collect())
        .collect();

        let input = vec![input.concat()];

        let result = day4_solve(&input).unwrap();
        assert_eq!(result, 16);
    }
}
