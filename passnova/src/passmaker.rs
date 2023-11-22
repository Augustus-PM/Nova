// password maker passmaker.rs

use rand::Rng;

// password generator algorithm
pub struct PassMaker {
    pub length: usize, // length of password, user input 6..64
    pub password: String, // password generated
}

impl PassMaker {
    pub fn new(length: usize) -> PassMaker {
        PassMaker {
            length,
            password: String::new(),
        }
    }

    pub fn generate(&mut self) {
        let mut rng = rand::thread_rng();
        let mut i = 0;
        while i < self.length {
            let c = rng.gen_range(0..=2);
            if c == 0 {
                let c = rng.gen_range(97..=122);
                let c = c as u8 as char;
                self.password.push(c);
            }
            if c == 1 {
                let c = rng.gen_range(65..=90);
                let c = c as u8 as char;
                self.password.push(c);
            }
            if c == 2 {
                let c = rng.gen_range(33..=47);
                let c = c as u8 as char;
                self.password.push(c);
            }
            i += 1;
        }
        PassMaker::safes(&mut self.password);
    }
    

    pub fn print(&self) {
        println!("{}", self.password);
    }

    // password safe check
    pub fn safes(password: &mut String) {
        let mut safe = false;
        let mut i = 0;
        while i < password.len() {
            let c = password.chars().nth(i).unwrap();
            if c.is_ascii_alphabetic() {
                safe = true;
            }
            if c.is_ascii_digit() {
                safe = true;
            }
            if c.is_ascii_punctuation() {
                safe = true;
            }
            i += 1;
        }
        if safe == false {
            password.pop();
        }
    }
}