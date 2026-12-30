use crate::*;

pub fn install() {
    gort::fmt::write_through_os(|text| {
        Stdout.load().Write(text);
    });
}
