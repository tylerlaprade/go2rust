//! net/url's function without a body.

use crate::mem::Ptr;
use crate::string::GoString;

/// badSetPath is (*URL).setPath under the name other modules linkname
/// to; the directive that says so is on setPath. Nothing in the standard
/// library calls it, and the runtime cannot call the translated method.
pub fn badSetPath<U, E>(_u: Ptr<U>, _p: GoString) -> E {
    crate::panic::go_panic(crate::iface::Iface::new(GoString::lit("go2rust: net/url.badSetPath (a linkname of (*URL).setPath) is not supported")))
}
