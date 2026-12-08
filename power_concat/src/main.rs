use std::alloc::{alloc, handle_alloc_error, Layout};

fn power_concat(s: &str, n: usize) -> String {
	let tot = s.len() * n;

	if tot == 0 {
		return String::new();
	}
	let buffer = Layout::array::<u8>(tot).expect("too much memory requested");

	unsafe {
		let buf: *mut u8 = alloc(buffer);
		if buf.is_null() {
			handle_alloc_error(buffer);
		}

		let s_buff = s.as_ptr();
		for j in 0..n {
			for i in 0..s.len() {
				*buf.add(j * s.len() + i) = *s_buff.add(i);
			}
		}
		String::from_raw_parts(buf, tot, tot)
	}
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
	let n: usize = 10;
	println!("Concatenating '{s1}' {n} times: '{}'", power_concat(&s1, n))
}
