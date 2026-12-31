use crate::float;
use crate::input::Input;
use crate::integer;

pub trait Fill {
    fn fill(&mut self, input: &mut Input) -> Result<(), String>;
}

pub trait Value: Fill {}

macro_rules! integers {
    ($($integer:ty)*) => {$(
        impl Value for $integer {}

        impl Fill for $integer {
            fn fill(&mut self, input: &mut Input) -> Result<(), String> {
                *self = integer::scan(input, <$integer>::MIN != 0)?;
                Ok(())
            }
        }
    )*};
}

integers!(i8 i16 i32 i64 isize u8 u16 u32 u64 usize);

impl Value for f32 {}

impl Fill for f32 {
    fn fill(&mut self, input: &mut Input) -> Result<(), String> {
        *self = float::scan(input)?;
        Ok(())
    }
}

impl Value for f64 {}

impl Fill for f64 {
    fn fill(&mut self, input: &mut Input) -> Result<(), String> {
        *self = float::scan(input)?;
        Ok(())
    }
}

impl Value for bool {}

impl Fill for bool {
    fn fill(&mut self, input: &mut Input) -> Result<(), String> {
        input.skip_space()?;
        let first = input.next()?;
        let (value, rest) = match first {
            Some('1') => (true, ""),
            Some('t' | 'T') => (true, "rue"),
            Some('f' | 'F') => (false, "alse"),
            _ => (false, ""),
        };
        for (index, letter) in rest.char_indices() {
            let either_case = format!("{letter}{}", letter.to_ascii_uppercase());
            if !input.accept(&either_case, &mut String::new())? {
                if index == 0 {
                    break;
                }
                return Err("syntax error scanning boolean".to_string());
            }
        }
        *self = value;
        Ok(())
    }
}

impl Value for String {}

impl Fill for String {
    fn fill(&mut self, input: &mut Input) -> Result<(), String> {
        *self = word(input)?;
        Ok(())
    }
}

impl Value for Vec<u8> {}

impl Fill for Vec<u8> {
    fn fill(&mut self, input: &mut Input) -> Result<(), String> {
        *self = word(input)?.into_bytes();
        Ok(())
    }
}

fn word(input: &mut Input) -> Result<String, String> {
    input.skip_space()?;
    let mut word = String::new();
    while let Some(c) = input.next()? {
        if c.is_whitespace() {
            input.put_back(c);
            break;
        }
        word.push(c);
    }
    Ok(word)
}
