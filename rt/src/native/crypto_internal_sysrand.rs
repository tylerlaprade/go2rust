//! crypto/internal/sysrand's runtime hook.

use crate::string::GoString;

pub fn fatal(s: GoString) {
    super::fatal(&s)
}
