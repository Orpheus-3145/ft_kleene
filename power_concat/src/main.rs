fn power_concat(s1: &str, n: usize) -> String {
    String::from(s1).repeat(n)
}

#[cfg(test)]
mod test_concat {
	use super::power_concat;

	#[test]
	fn test_concat_base() {
		let s1 = String::from("Hello");
        let n = 10;
		assert_eq!("HelloHelloHelloHelloHelloHelloHelloHelloHelloHello", power_concat(&s1, n));
	}

	#[test]
	fn test_concat_one() {
		let s1 = String::from("Hello");
        let n = 1;
		assert_eq!("Hello", power_concat(&s1, n));
	}

	#[test]
	fn test_concat_empty() {
		let s1 = String::new();
        let n = 1;
		assert_eq!("", power_concat(&s1, n));
	}

	#[test]
	fn test_concat_empty_zero() {
		let s1 = String::new();
        let n = 0;
		assert_eq!("", power_concat(&s1, n));
	}
}

fn main() {
	let s1 = String::from("Hello");
	let s2 = String::from(" World!");
	println!("Power concat of '{s1}' and '{s2}': '{}'", power_concat(&s1, 10))
}
