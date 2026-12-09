pub fn part01(input: PuzzleInput) -> String {
    let PuzzleInput { seed, password_start, password_len } = input;

    let mut builder = Vec::from(seed);

    for n in 1..=calc_n_for_len(seed.len(), password_start + password_len) {
        let nth_idx = n-1;
        // copy n characters starting at index n - 1 to end of string reversed
        let mut tail = builder[nth_idx..nth_idx+n].to_vec();
        tail.reverse();
        builder.append(&mut tail)
    }

    let password_start_idx = password_start-1;
    String::from_utf8(
        builder[password_start_idx..password_start_idx+password_len].to_vec()
    ).unwrap()
}

pub fn part02(input: PuzzleInput) -> String {
    let PuzzleInput { seed, password_start, password_len } = input;
    let password_start = password_start + 100000000000000;

    let required_iterations = calc_n_for_len(password_start, password_len);

    // thou shalt not brute force this

    "".to_string()
}

/// Calculates the length of the password source string after `n` iterations of the algorithm, 
/// following the formula:
///
/// `len = start_len + n(n + 1) / 2`
///
/// # Examples
/// 
/// ```
/// use day08::len_at_iter_n;
///
/// assert_eq!(len_at_iter_n(5, 1), 6);
/// assert_eq!(len_at_iter_n(5, 2), 8);
/// assert_eq!(len_at_iter_n(5, 10), 60);
/// assert_eq!(len_at_iter_n(5, 11), 71);
/// ```
pub fn len_at_iter_n(start_len: usize, n: usize) -> usize {
    start_len + (n * (n + 1)) / 2
}

/// Calculates the inverse of `day08::len_at_iter_n`, where given a `desired_len`, this function
/// calculates the minium number of iterations of the algorithm (starting with a string `start_len`
/// long) that would be required to achieve a string that is at least `desired_len` long.
///
/// # Examples
///
/// ```
/// use day08::calc_n_for_len;
///
/// assert_eq!(calc_n_for_len(5, 5), 0);
/// assert_eq!(calc_n_for_len(5, 10), 3); // after 3 iterations the len is 11, but after 2 it's 8
/// assert_eq!(calc_n_for_len(5, 72), 12);
pub fn calc_n_for_len(start_len: usize, desired_len: usize) -> usize {
    // starting formula:
    //
    // desired_len <= start_len + n(n + 1) / 2
    //
    // rework for find n in terms of desired_len and start_len:
    //
    // let d = desired_len - start_len
    //
    // d <= n(n + 1) / 2
    // 2d <= n^2 + n
    // 0 <= n^2 + n - 2d
    // n >= (-1 + sqrt(1 + 8d))/2
    // n = ciel((-1 + sqrt(1 + 8d))/2)
    if desired_len <= start_len {
        return 0;
    }

    let d = (desired_len - start_len) as f64;

    (((1.0 + 8.0 * d).sqrt() - 1.0) / 2.0).ceil() as usize
}

pub struct PuzzleInput<'a> {
    seed: &'a [u8],
    password_start: usize,
    password_len: usize
}

#[cfg(test)]
mod day08_tests {
    use super::*;

    const EXAMPLE: PuzzleInput = PuzzleInput {
        seed: "abcde".as_bytes(),
        password_start: 60,
        password_len: 8
    };
    const INPUT: PuzzleInput = PuzzleInput {
        seed: "ndsmjrhf".as_bytes(),
        password_start: 1489,
        password_len: 16
    };

    #[test]
    fn part01_example() {
        assert_eq!(part01(EXAMPLE), "dceacbed")
    }

    #[test]
    fn part01_input() {
        assert_eq!(part01(INPUT), "hrjmnmnfhrjdsnfm")
    }

    #[test]
    fn part02_example() {
        assert_eq!(part02(EXAMPLE), "edebcaac")
    }

    #[test]
    fn part02_input() {
        assert_eq!(part02(INPUT), "")
    }
}
