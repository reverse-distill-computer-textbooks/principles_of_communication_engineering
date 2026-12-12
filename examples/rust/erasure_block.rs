//! Offline block-code ML decoding after hard decisions and erasures.
use std::collections::HashSet;

fn codebook(rows: &[u64], n: u32) -> Result<Vec<u64>, &'static str> {
    if !(1..=63).contains(&n) || !(1..=12).contains(&rows.len()) {
        return Err("width must be 1..63 and row count 1..12");
    }
    if rows.iter().any(|r| *r >= 1 << n) {
        return Err("row outside block");
    }
    let mut words = vec![0];
    for row in rows {
        let next: Vec<_> = words.iter().map(|w| w ^ row).collect();
        words.extend(next);
    }
    if words.iter().collect::<HashSet<_>>().len() != words.len() {
        return Err("generator is not full rank");
    }
    Ok(words)
}

fn decode(received: u64, known: u64, words: &[u64], n: u32)
    -> Result<Option<usize>, &'static str>
{
    if !(1..=63).contains(&n) || words.is_empty() || received >= 1 << n
        || known >= 1 << n || words.iter().any(|w| *w >= 1 << n)
    {
        return Err("word or mask outside block");
    }
    let mut best = n + 1;
    let mut winner = None;
    for (message, word) in words.iter().enumerate() {
        let distance = ((received ^ word) & known).count_ones();
        if distance < best {
            best = distance;
            winner = Some(message);
        } else if distance == best {
            winner = None;
        }
    }
    Ok(winner)
}

fn main() {
    let words = codebook(&[0b00111, 0b11001], 5).unwrap();
    let printable: Vec<_> = words.iter().map(|w| format!("{w:05b}")).collect();
    println!("codewords: {}", printable.join(" "));
    for (received, known) in [(0b00111, 0b11111), (0b00110, 0b11110),
                               (0b00110, 0b11000), (0b11011, 0b11111)] {
        let value = match decode(received, known, &words, 5).unwrap() {
            Some(message) => format!("message {message}"),
            None => String::from("ambiguous"),
        };
        println!("received {received:05b}, known {known:05b}: {value}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_product_oracle() {
        let mut count = 0;
        for (n, rows, reference) in [
            (3, vec![7], vec![0, 7]),
            (5, vec![7, 25], vec![0, 7, 25, 30]),
        ] {
            let words = codebook(&rows, n).unwrap();
            assert_eq!(words, reference);
            for known in 0..1 << n {
                for received in 0..1 << n {
                    // Condition on known positions. A match has probability 4/5;
                    // a mismatch has 1/5. Common denominator drops out.
                    let likelihood: Vec<u64> = reference.iter().map(|&word| {
                        (0..n).map(|j| {
                            if (known >> j) % 2 == 0 { 1 }
                            else if (received >> j) % 2 == (word >> j) % 2 { 4 }
                            else { 1 }
                        }).product()
                    }).collect();
                    let peak = *likelihood.iter().max().unwrap();
                    let maxima: Vec<_> = likelihood.iter().enumerate()
                        .filter_map(|(m, &p)| (p == peak).then_some(m)).collect();
                    let want = if maxima.len() == 1 { Some(maxima[0]) } else { None };
                    assert_eq!(decode(received, known, &words, n).unwrap(), want);
                    count += 1;
                }
            }
        }
        assert_eq!(count, 1_088);
    }

    #[test]
    fn distance_guarantee() {
        let words = codebook(&[7, 25], 5).unwrap();
        let mut count = 0;
        for (message, &word) in words.iter().enumerate() {
            for known in 0u64..32 {
                for errors in 0u64..32 {
                    if errors & !known == 0 && 2 * errors.count_ones() + 5 - known.count_ones() < 3 {
                        assert_eq!(decode(word ^ errors, known, &words, 5).unwrap(), Some(message));
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, 84);
    }

    #[test]
    fn reject_bad_inputs() {
        for rows in [&[][..], &[0][..], &[32][..], &[7, 7][..]] {
            assert!(codebook(rows, 5).is_err());
        }
        assert_eq!(decode(3, 0, &[0, 7], 3).unwrap(), None);
        assert!(decode(0, 8, &[0, 7], 3).is_err());
        assert!(decode(0, 7, &[0, 8], 3).is_err());
        assert!(decode(0, 0, &[], 3).is_err());
    }
}
