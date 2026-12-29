use crate::{File, Stdout};

pub fn install() {
    gort::fmt::write_through_os(|text| {
        File::Write(Stdout().load(), text);
    });
}
