#![doc = include_str!("../README.md")]

mod float;
mod input;
mod integer;
mod value;

use input::{Input, Newline};
use std::fmt;
pub use value::Value;

pub fn scan_like_go(values: &mut [&mut dyn Value]) -> Result<usize, Error> {
    fill(&mut Input::new(Newline::Space), values)
}

pub fn scan_line_like_go(values: &mut [&mut dyn Value]) -> Result<usize, Error> {
    let mut input = Input::new(Newline::End);
    let count = fill(&mut input, values)?;
    input
        .finish_line()
        .map_err(|message| Error { count, message })?;
    Ok(count)
}

fn fill(input: &mut Input, values: &mut [&mut dyn Value]) -> Result<usize, Error> {
    for (count, value) in values.iter_mut().enumerate() {
        value
            .fill(input)
            .map_err(|message| Error { count, message })?;
    }
    Ok(values.len())
}

#[derive(Debug)]
pub struct Error {
    count: usize,
    message: String,
}

impl Error {
    #[must_use]
    pub fn count(&self) -> usize {
        self.count
    }

    #[must_use]
    pub fn is_eof(&self) -> bool {
        self.message == input::EOF
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
