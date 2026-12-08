fn kleene_star_card(n_symbols: usize, len: usize) -> usize {
	let mut tot: usize = 0;		// kleene start always has the empty word
	for i in 0..len + 1 {
		tot += tot.strict_add(n_symbols.strict_pow(i as u32));
	}
	tot
}

fn kleene_star_gen(s: &str, len: usize) -> Vec<String> {
	let chars: Vec<char> = s.chars().collect();		// symbols
	let n_symbols = chars.len();				// n symbols

	let kleene_card: usize = kleene_star_card(n_symbols, len);
	let mut kleene_star: Vec<String> = Vec::with_capacity(kleene_card);
	kleene_star.push(String::from(""));

	if (n_symbols == 0) || (len == 0) {
		return kleene_star;
	}

	for i in 1..len + 1 {
		let mut indexes: Vec<usize> = vec![0; i];		// symbols indexes
		let mut word: Vec<char> = vec!['-'; i];

		'main: loop {
			for j in 0..i {
				word[j] = chars[indexes[j]];
			}
			kleene_star.push(String::from_iter(&word));

			let mut index_pos = i - 1;
			while indexes[index_pos] == n_symbols - 1 {
				if index_pos == 0 {
					break 'main;
				}
				indexes[index_pos] = 0;
				index_pos -= 1;
			}
			indexes[index_pos] += 1;
		}
	}
	kleene_star
}


fn main() {
	let alphabet = "abc";
	let len = 2;

	println!("Combination of alphabet '{alphabet}' in {len} slots");
	let chars: Vec<char> = alphabet.chars().collect();		// symbols
	let n_symbols = chars.len();	
	println!("Number of different combinations: {}", kleene_star_card(n_symbols, len));
	let kleene = kleene_star_gen(&alphabet, len);
	for item in &kleene {
		println!("\tword: '{item}'");
	}
}
