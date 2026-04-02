#![allow(unused)]
pub enum RESP {
    Array(Vec<RESP>),
    BulkString(String),
    Primitive(String), // I don't actually need to parse primitives yet lol
    Pass,
}

impl RESP {
    pub fn parse(package: &str) -> RESP {
        match package.as_bytes()[0] {
            b':' => parse_array(&package[1..]),
            b'$' => parse_bulk_string(&package[1..]),
            _ => RESP::Primitive(String::from(package)),
        }
    }
}

#[inline]
fn parse_array(stream: &str) -> RESP {
    RESP::Pass
}

#[inline]
fn parse_bulk_string(package: &str) -> RESP {
    let data_str: &str = package.split("\r\n").next().unwrap();
    let len: usize = data_str.parse().unwrap();
    let start: usize = data_str.len() + 2; // "\r\n" is 2 chars long!
    let unwrapped: String = String::from(&package[start..(start + len)]);

    RESP::parse(&unwrapped)
}

#[cfg(test)]
mod tests {

    #[test]
    fn validate_simple_bulk_string() {}

    #[test]
    fn validate_nested_bulk_string() {}
}
