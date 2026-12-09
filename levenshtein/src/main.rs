use std::cmp::min;

struct Matrix {
	rows: usize,
	cols: usize,
	data: Vec<usize>
}

impl Matrix {
	fn new(rows: usize, cols: usize) -> Matrix {
		Self{rows, cols, data: vec![0; rows * cols]}
	}

	fn get(&self, row: usize, col: usize) -> usize {
		self.data[self.cols * row + col]
	}

	fn set(&mut self, row: usize, col: usize, value: usize) {
		self.data[self.cols * row + col] = value;
	}
}

fn levenshtein_distance(s1: &str, s2: &str) -> usize {
	let v_s1: Vec<char> = s1.chars().collect();
	let v_s2: Vec<char> = s2.chars().collect();
	let len_v_s1 = v_s1.len();
	let len_v_s2 = v_s2.len();

	let mut leven_dist_matrix = Matrix::new(len_v_s1 + 1, len_v_s2 + 1);

	for i in 0..len_v_s1 + 1 {		// row
		leven_dist_matrix.set(i, 0, i);
	}

	for i in 0..len_v_s2 + 1 {		// col
		leven_dist_matrix.set(0, i, i);
	}

	for i in 1..len_v_s1 + 1 {
		for j in 1..len_v_s2 + 1 {
			let cost = if v_s1[i - 1] == v_s2[j - 1] { 0 } else { 1 };

			leven_dist_matrix.set(
				i,
				j,
				min(
					leven_dist_matrix.get(i, j - 1) + 1,
					min(
						leven_dist_matrix.get(i - 1, j) + 1,
						leven_dist_matrix.get(i - 1, j - 1) + cost
					)
				)
			);
		}
	}
	leven_dist_matrix.get(len_v_s1, len_v_s2)
}

#[cfg(test)]
mod test_levenshtein {
	use super::levenshtein_distance;

	#[test]
	fn leven_dist_base() {
		assert_eq!(3, levenshtein_distance("kitten", "sitting"));
	}

	#[test]
	fn leven_dist_both_empty() {
		assert_eq!(0, levenshtein_distance("", ""));
	}

	#[test]
	fn leven_dist_first_empty() {
		assert_eq!(3, levenshtein_distance("", "abc"));
	}

	#[test]
	fn leven_dist_second_empty() {
		assert_eq!(3, levenshtein_distance("abc", ""));
	}

	#[test]
	fn leven_dist_equal() {
		assert_eq!(0, levenshtein_distance("abc", "abc"));
	}

	#[test]
	fn leven_dist_single_char() {
		assert_eq!(1, levenshtein_distance("a", "b"));
	}

	#[test]
	fn leven_dist_substitution() {
		assert_eq!(1, levenshtein_distance("abc", "abd"));
	}

	#[test]
	fn leven_dist_deletion_front() {
		assert_eq!(1, levenshtein_distance("abc", "bc"));
	}

	#[test]
	fn leven_dist_insertion_front() {
		assert_eq!(1, levenshtein_distance("bc", "abc"));
	}

	#[test]
	fn leven_dist_insertion_middle() {
		assert_eq!(1, levenshtein_distance("ac", "abc"));
	}

	#[test]
	fn leven_dist_insertion_end() {
		assert_eq!(1, levenshtein_distance("ab", "abc"));
	}

	#[test]
	fn leven_dist_base_symmetric() {
		assert_eq!(3, levenshtein_distance("sitting", "kitten"));
	}

	#[test]
	fn leven_dist_flaw_lawn() {
		assert_eq!(2, levenshtein_distance("flaw", "lawn"));
	}

	#[test]
	fn leven_dist_saturday_sunday() {
		assert_eq!(3, levenshtein_distance("saturday", "sunday"));
	}

	#[test]
	fn leven_dist_intention_execution() {
		assert_eq!(5, levenshtein_distance("intention", "execution"));
	}

	#[test]
	fn leven_dist_gumbo_gambol() {
		assert_eq!(2, levenshtein_distance("gumbo", "gambol"));
	}

	#[test]
	fn leven_dist_swap() {
		assert_eq!(2, levenshtein_distance("ab", "ba"));
	}

	#[test]
	fn leven_dist_reversed() {
		assert_eq!(2, levenshtein_distance("abc", "cba"));
	}

	#[test]
	fn leven_dist_unicode_substitution() {
		assert_eq!(1, levenshtein_distance("caffè", "caffe"));
	}

	#[test]
	fn leven_dist_unicode_insertion() {
		assert_eq!(1, levenshtein_distance("città", "cità"));
	}
}


fn main() {
	let s1 = "dio";
	let s2 = "zio";
	println!("Levenshtein distance between '{s1}' and '{s2}' is: {}", levenshtein_distance(&s1, &s2));
}
