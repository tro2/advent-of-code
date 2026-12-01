/// Takes the given newline-separated str and parses a usize list from it
pub fn usize_vec_from_str(input: &str) -> Vec<usize> {
    input
        .split('\n')
        .filter_map(|x| x.parse::<usize>().ok())
        .collect::<Vec<usize>>()
}
