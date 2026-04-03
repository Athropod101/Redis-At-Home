#![allow(dead_code)]

use ::std::{
    collections::HashMap,
    thread,
    time::{Duration, SystemTime},
};

pub struct Vault {
    data: HashMap<String, Item>,
}

impl Vault {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: String) {
        let item = Item::store(value);
        self.data.insert(key, item);
        /*\
         * NOTE: HashMap<K,V>.insert() -> Option<V> where:
         * if K did not already exist => None,
         * if K did already exist     => The V previously stored.
         * I am ignoring this, but very important to know in the future.
        \*/
    }

    pub fn set_exp(&mut self, key: String, value: String, exp: Duration) {
        let mut item = Item::store(value);
        item.set_expiration(exp);
        self.data.insert(key, item);
    }

    pub fn get(&mut self, key: &String) -> Option<&String> {
        match self.is_expired(key) {
            None => None,
            Some(true) => {
                self.data.remove(key);
                None
            }
            Some(false) => Some(self.data.get(key).unwrap().access().unwrap()),
        }
    }

    fn is_expired(&self, key: &String) -> Option<bool> {
        // Used by <get> method so the borrow checker will stop whining about mutable and immutable
        // references...
        //
        // Error value is false for non-existent key and true for expired key
        match self.data.get(key) {
            None => None,
            Some(value) => match value.access() {
                None => Some(true),
                Some(_) => Some(false),
            },
        }
    }
}

struct Item {
    item: String,
    expiration: Option<SystemTime>,
}

impl Item {
    fn store(item: String) -> Self {
        Self {
            item: item,
            expiration: None,
        }
    }

    fn set_expiration(&mut self, expiration: Duration) {
        self.expiration = SystemTime::now().checked_add(expiration);
    }

    fn access(&self) -> Option<&String> {
        match self.expiration {
            None => Some(&self.item),
            Some(expiration) => match expiration.elapsed() {
                // NOTE: .elapsed() errors when time has NOT been reached (key has not expired.)
                Err(_) => Some(&self.item),
                Ok(_) => None,
            },
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    mod vault_struct {
        use super::*;

        #[test]
        fn get_ok() {
            let mut vault = Vault::new();
            let key = String::from("Rust");
            let value = String::from("Is pretty neat!");
            vault.set(key.clone(), value.clone());
            let result = vault.get(&key);
            assert_eq!(result, Some(&value)); // Did you retreive the key correctly?
            assert_eq!(vault.data.contains_key(&key), true); // Is HashMap untouched?
        }

        #[test]
        fn get_none() {
            let mut vault = Vault::new();
            let key = String::from("I'm not real!");
            let result = vault.get(&key);
            assert_eq!(result, None); // Was there no key?
        }

        #[test]
        fn get_expired() {
            let mut vault = Vault::new();
            let key = String::from("Rust");
            let value = String::from("Is pretty neat!");
            let exp = Duration::from_millis(100);
            vault.set_exp(key.clone(), value.clone(), exp);
            thread::sleep(exp);
            let result = vault.get(&key);
            assert_eq!(result, None); // Was key expired?
            assert_eq!(vault.data.contains_key(&key), false); // Was they key purged?
        }

        #[test]
        fn get_not_expired() {
            let mut vault = Vault::new();
            let key = String::from("Rust");
            let value = String::from("Is pretty neat!");
            let exp = Duration::from_millis(100);
            vault.set_exp(key.clone(), value.clone(), exp);
            let result = vault.get(&key);
            assert_eq!(result, Some(&value));
        }
    }
    mod item_struct {
        use super::*;

        fn make() -> Item {
            Item::store("Hello".to_string())
        }

        fn make_exp() -> Item {
            let mut item = make();
            let timer = Duration::from_millis(200);
            item.set_expiration(timer);
            item
        }

        #[test]
        fn store() {
            let item = make();
            assert_eq!(item.item, "Hello".to_string());
            assert_eq!(item.expiration, None);
        }

        #[test]
        fn set_expiration() {
            let mut item = make();
            let timer = Duration::from_secs(1);
            item.set_expiration(timer);
            let exp_timer = item.expiration.unwrap().elapsed().unwrap_err().duration();
            assert_eq!(exp_timer.as_secs_f32().round(), timer.as_secs_f32());
        }

        #[test]
        fn access_ok() {
            let item = make_exp();
            let access = item.access();
            assert_eq!(access.unwrap(), "Hello");
            assert_ne!(access, None);
        }

        #[test]
        fn access_exp() {
            let item = make_exp();
            thread::sleep(Duration::from_millis(200));
            let access = item.access();
            assert_eq!(access, None);
        }
    }
}
