fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    gort_positions::check_flags()?;
    if std::env::var("PROFILE").as_deref() == Ok("debug") {
        return Ok(());
    }
    gort_positions::build()
}
