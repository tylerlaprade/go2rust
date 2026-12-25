fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if std::env::var("PROFILE").as_deref() == Ok("debug") {
        return Ok(());
    }
    gort_positions::build()
}
