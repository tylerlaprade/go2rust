fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if std::env::args_os().len() == 1 && gort_positions::withheld() {
        return Ok(());
    }
    if std::env::var("PROFILE").as_deref() == Ok("debug") {
        return Ok(());
    }
    gort_positions::build()
}
