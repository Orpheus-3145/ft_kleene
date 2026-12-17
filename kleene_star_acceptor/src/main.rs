fn binary_search(container: &Vec<char>, start: usize, end: usize, to_find: char) -> bool {
	if start > end {
		return false;
	}
	let center = (end + start) / 2;
	if container[center] < to_find {
		binary_search(container, center + 1, end, to_find)
	} else if container[center] > to_find {
		binary_search(container, start, center, to_find)
	} else {
		true
	}
}

// O((n+m)log(m))
// binary search
fn kleene_star_acceptor(alpha: &str, input: &str) -> bool {
	if input.is_empty() {
		return true;
	} else if alpha.is_empty() {
		return false;
	}

	let mut alpha_chars: Vec<char> = alpha.chars().collect();
	alpha_chars.sort_unstable();

	for letter in input.chars() {
		if !binary_search(&alpha_chars, 0, alpha_chars.len(), letter) {
			return false;
		}
	}
	true
}

#[cfg(test)]
mod kleene_star_acceptor_test {
	use super::kleene_star_acceptor;

	#[test]
	fn kleene_star_acceptor_basic1() {
		let alphabet = "abc";
		let input = "a";
		assert!(kleene_star_acceptor(alphabet, input));
	}

	#[test]
	fn kleene_star_acceptor_basic2() {
		let alphabet = "abc";
		let input = "ac";
		assert!(kleene_star_acceptor(alphabet, input));
	}

	#[test]
	fn kleene_star_acceptor_basic3() {
		let alphabet = "abc";
		let input = "abc";
		assert!(kleene_star_acceptor(alphabet, input));
	}

	#[test]
	fn kleene_star_acceptor_not1() {
		let alphabet = "abc";
		let input = "d";
		assert!(!kleene_star_acceptor(alphabet, input));
	}

	#[test]
	fn kleene_star_acceptor_not2() {
		let alphabet = "abc";
		let input = "ad";
		assert!(!kleene_star_acceptor(alphabet, input));
	}

	#[test]
	fn kleene_star_acceptor_empty_alpha() {
		let alphabet = "";
		let input = "a";
		assert!(!kleene_star_acceptor(alphabet, input));
	}

	#[test]
	fn kleene_star_acceptor_empty_input() {
		let alphabet = "abc";
		let input = "";
		assert!(kleene_star_acceptor(alphabet, input));
	}

	#[test]
	fn kleene_star_acceptor_both_empty() {
		let alphabet = "";
		let input = "";
		assert!(kleene_star_acceptor(alphabet, input));
	}

	#[test]
	fn kleene_star_acceptor_smaller_alpha() {
		let alphabet = "b";
		let input = "a";
		assert!(!kleene_star_acceptor(alphabet, input));
	}
}

fn main() {
	let alphabet = "b";
	let input = "a";
	println!("Is {input} inside the kleene* of {alphabet}: {}", kleene_star_acceptor(alphabet, input));
}
