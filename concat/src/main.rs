use std::alloc::{alloc, handle_alloc_error, Layout};

fn concat(s1: &str, s2: &str) -> String {
	let len1 = s1.len();
	let len2 = s2.len();
	let tot = len1.checked_add(len2).expect("overflow!");

	if tot == 0 {
		return String::new();
	}
	let buffer = Layout::array::<u8>(tot).expect("too much memory requested");

	unsafe {
		let buf: *mut u8 = alloc(buffer);
		if buf.is_null() {
			handle_alloc_error(buffer);
		}

		let buf1 = s1.as_ptr();
		for i in 0..len1 {
			*buf.add(i) = *buf1.add(i);
		}

		let buf2 = s2.as_ptr();
		for i in 0..len2 {
			*buf.add(len1 + i) = *buf2.add(i);
		}

		String::from_raw_parts(buf, tot, tot)
	}

}

#[cfg(test)]
mod test_concat {
	use super::concat;

	#[test]
	fn test_concat_base() {
		let s1 = String::from("Hello");
		let s2 = String::from(" world!");
		assert_eq!("Hello world!", concat(&s1, &s2));
	}

	#[test]
	fn test_concat_inverted() {
		let s1 = String::from("Hello");
		let s2 = String::from(" world!");
		assert_eq!(" world!Hello", concat(&s2, &s1));
	}

	#[test]
	fn test_concat_one_empty() {
		let s1 = String::from("Hello");
		assert_eq!("Hello", concat("", &s1));
	}

	#[test]
	fn test_concat_other_empty() {
		let s2 = String::from(" world!");
		assert_eq!(" world!", concat("", &s2));
	}

	#[test]
	fn test_concat_both_empty() {
		assert_eq!("", concat("", ""));
	}

	#[test]
	fn test_concat_new_line() {
		let s1 = String::from("Hello");
		let s2 = String::from("\n");
		assert_eq!("Hello\n", concat(&s1, &s2));
	}

	#[test]
	fn test_concat_self() {
		let s1 = String::from("Hello");
		assert_eq!("HelloHello", concat(&s1, &s1));
	}

	#[test]
	fn test_concat_null() {
		let s1 = String::from("\0");
		let s2 = String::from("Hello");
		assert_eq!("\0Hello", concat(&s1, &s2));
	}

	#[test]
	fn test_concat_big() {
		let s1 = String::from("Hello").repeat(1000);
		let s2 = String::from(" world!").repeat(1000);
		assert_eq!("HelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHelloHello world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world! world!", concat(&s1, &s2));
	}
}

fn main() {
	let s1 = String::from("Hello");
	let s2 = String::from(" World!");
	println!("Concat of '{s1}' and '{s2}': '{}'", concat(&s1, &s2))
}
