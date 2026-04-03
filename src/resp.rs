#![allow(unused)]

pub struct Commands {
    pub list: Vec<String>,
    pub len: usize,
}

impl Commands {
    pub fn new(raw: Vec<String>) -> Self {
        Self {
            len: raw.len(),
            list: raw,
        }
    }
}

pub enum PKG {
    BULK,
    SIMPLE,
    NULL,
}

impl PKG {
    pub fn wrap(package: &str, style: PKG) -> String {
        let fmt = {
            match style {
                PKG::BULK => format!("${}\r\n", package.len()),
                PKG::SIMPLE => "+".to_string(),
                PKG::NULL => return "$-1\r\n".to_string(),
            }
        };
        format!("{}{}\r\n", fmt, package)
    }
}

const DELIM_LENGTH: usize = 2; // "\r\n"
pub fn parse_cli(package: &str) -> Option<Commands> {
    match package.as_bytes()[0] {
        b'*' => Some(parse_array(&package)),
        _ => None,
    }
}

fn get_data_size(package: &str) -> (usize, usize) {
    let data_slice: &str = package.split("\r\n").next().unwrap();
    let size: usize = data_slice[1..].parse().unwrap(); // Ignore the type byte
    let start: usize = data_slice.len() + DELIM_LENGTH;
    (size, start)
}

#[inline]
fn parse_array(package: &str) -> Commands {
    let (sz, start) = get_data_size(&package);
    let mut array: Vec<String> = Vec::with_capacity(sz);
    let mut idx: usize = start;
    for i in 0..sz {
        let blk_str = String::from(unwrap_bulk_string(&package[idx..], Some(&mut idx)));
        println!("{}", &blk_str);
        array.push(blk_str);
    }
    Commands::new(array)
}

#[inline]
fn unwrap_bulk_string(package: &str, counter: Option<&mut usize>) -> String {
    let (len, start) = get_data_size(&package);
    match counter {
        Some(i) => *i += start + len + DELIM_LENGTH,
        None => (),
    }
    String::from(&package[start..(start + len)])
}

#[cfg(test)]
mod bulk_string_tests {
    use super::*;

    #[test]
    fn simple_validation() {
        let blk_str = "$3\r\nSam\r\n".to_string();
        let result = unwrap_bulk_string(&blk_str, None);
        println!("{}", result);
        assert_eq!(result, "Sam".to_string());
    }

    #[test]
    fn validate_counter_increment() {
        let blk_str = "$1\r\nB\r\n".to_string();
        let mut counter: usize = 0;
        unwrap_bulk_string(&blk_str, Some(&mut counter));
        println!("{}", counter);
        assert_eq!(counter, 7)
    }

    #[test]
    fn test_overflow() {
        let blk_str = "$5\r\nFried\r\ndafjlha".to_string();
        let result = unwrap_bulk_string(&blk_str, None);
        println!("{}", result);
        assert_eq!(result, "Fried")
    }
}

#[cfg(test)]
mod array_tests {
    use super::*;

    #[test]
    fn one_element_array_test() {
        let arr = "*1\r\n$1\r\nA\r\n".to_string();
        let arr_parsed = parse_array(&arr);
        assert_eq!(arr_parsed.list[0], "A".to_string());
    }

    #[test]
    fn two_element_array_test() {
        let arr = "*2\r\n$1\r\nA\r\n$3\r\nEli\r\n".to_string();
        let arr_parsed = parse_array(&arr);
        assert_eq!(arr_parsed.list[0], "A".to_string());
        assert_eq!(arr_parsed.list[1], "Eli".to_string());
    }
}
