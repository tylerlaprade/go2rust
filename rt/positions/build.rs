fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("PROFILE").as_deref() == Ok("debug") {
        return Ok(());
    }
    gort_positions::build()
}
