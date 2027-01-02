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

func isFailure(parse string) string {
	return `
pub(super) fn is_failure(error: &Failure, target: &Failure) -> bool {
    let mut current: Option<&(dyn std::error::Error + 'static)> = Some(error.as_ref());
    while let Some(e) = current {
        if std::ptr::addr_eq(e, target.as_ref()) { return true; }
` + parse + `        current = e.source();
    }
    false
}
`
}

const parseFailure = `        if let Some(number) = e.downcast_ref::<std::num::ParseIntError>() {
            use std::num::IntErrorKind::{NegOverflow, PosOverflow};
            let overflow = matches!(number.kind(), PosOverflow | NegOverflow);
            return %s;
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
    use std::num::IntErrorKind::{NegOverflow, PosOverflow};
    let error = match text.parse::<isize>() {
        Ok(n) => return (n, None),
        Err(error) => error,
    };
    let value = match error.kind() {
        PosOverflow => isize::MAX,
        NegOverflow => isize::MIN,
        _ => return (0, Some(std::sync::Arc::new(error))),
    };
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if let Err(e) = digits.parse::<usize>() && e.kind() != &PosOverflow {
        return (0, Some(std::sync::Arc::new(e)));
    }
    (value, Some(std::sync::Arc::new(error)))
}
`
