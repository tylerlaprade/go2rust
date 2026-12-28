pub const RuneError: char = '\u{FFFD}';

pub fn decode_rune(s: &[u8]) -> (char, isize) {
    let first = &s[..s.len().min(4)];
    let good = match std::str::from_utf8(first) {
        Ok(good) => good,
        Err(e) => std::str::from_utf8(&first[..e.valid_up_to()]).unwrap(),
    };
    match good.chars().next() {
        Some(c) => (c, c.len_utf8() as isize),
        None => (RuneError, first.len().min(1) as isize),
    }
}

pub fn runes(s: &[u8]) -> impl Iterator<Item = (isize, char)> {
    let mut i = 0;
    std::iter::from_fn(move || {
        let at = i;
        let (r, w) = decode_rune(&s[at as usize..]);
        i += w;
        (w > 0).then_some((at, r))
    })
}
