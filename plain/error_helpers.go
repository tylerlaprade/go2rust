package plain

const errorType = `pub(super) type Failure = std::sync::Arc<dyn std::error::Error + Send + Sync>;`

const contextError = `
#[derive(Debug)]
struct Context {
    message: String,
    cause: Option<Failure>,
}

impl std::fmt::Display for Context {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for Context {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause.as_deref().map(|e| e as _)
    }
}

`

const wrapError = `
pub(super) fn wrap(prefix: &str, cause: Option<Failure>) -> Failure {
    let message = match &cause {
        Some(error) => format!("{prefix}{error}"),
        None => format!("{prefix}%!w(<nil>)"),
    };
    std::sync::Arc::new(Context { message, cause })
}
`

const isFailure = `
pub(super) fn is_failure(error: &Failure, target: &Failure) -> bool {
    let mut current: Option<&dyn std::error::Error> = Some(error.as_ref());
    while let Some(e) = current {
        if std::ptr::addr_eq(e, target.as_ref()) { return true; }
        current = e.source();
    }
    false
}
`

const sameFailure = `
pub(super) fn same_failure(error: Option<&Failure>, target: Option<&Failure>) -> bool {
    match (error, target) {
        (Some(err), Some(cause)) => is_failure(err, cause),
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    }
}
`

const describeError = `
pub(super) fn describe(error: Option<&Failure>) -> String {
    error.map_or_else(|| "<nil>".to_string(), |e| e.to_string())
}
`

const strconvAtoi = `
pub(super) fn atoi(text: &str) -> (isize, Option<Failure>) {
    let negative = text.starts_with('-');
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let limit = isize::MAX as usize + usize::from(negative);
    let (value, cause) = match digits.parse::<usize>() {
        _ if digits.starts_with('+') => (0, invalid_syntax()),
        Ok(n) if n <= limit => {
            let n = n as isize;
            return (if negative { n.wrapping_neg() } else { n }, None);
        }
        Err(e) if e.kind() != &std::num::IntErrorKind::PosOverflow => (0, invalid_syntax()),
        Ok(_) | Err(_) => (if negative { isize::MIN } else { isize::MAX }, out_of_range()),
    };
    let prefix = format!("strconv.Atoi: parsing {text:?}: ");
    (value, Some(wrap(&prefix, Some(cause))))
}
`

const boxedAtoi = `
pub(super) fn atoi(text: &str) -> Result<isize, Box<dyn std::error::Error>> {
    let negative = text.starts_with('-');
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let limit = isize::MAX as usize + usize::from(negative);
    let problem = match digits.parse::<usize>() {
        _ if digits.starts_with('+') => "invalid syntax",
        Ok(n) if n <= limit => {
            let n = n as isize;
            return Ok(if negative { n.wrapping_neg() } else { n });
        }
        Err(e) if e.kind() != &std::num::IntErrorKind::PosOverflow => "invalid syntax",
        Ok(_) | Err(_) => "value out of range",
    };
    Err(format!("strconv.Atoi: parsing {text:?}: {problem}").into())
}
`
