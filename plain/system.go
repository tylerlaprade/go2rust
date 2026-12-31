package plain

const errorMessage = `
fn message(error: &std::io::Error) -> String {
    let mut text = error.to_string();
    if let Some(end) = text.rfind(" (os error ") {
        text.truncate(end);
    }
    if cfg!(unix) && text[1..].starts_with(|c: char| c.is_ascii_lowercase()) {
        text[..1].make_ascii_lowercase();
    }
    text
}
`
