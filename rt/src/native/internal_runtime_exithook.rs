use crate::func::Func;
use crate::string::GoString;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Hook {
    pub F: Func<dyn Fn() + Send + Sync>,
    pub RunOnFailure: bool,
}

pub fn Add(_h: Hook) {
    super::fatal(&GoString::lit("go2rust: exit hooks are not supported"))
}
