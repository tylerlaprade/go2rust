use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

pub(crate) struct Landing {
    _has_an_address: u8,
}

struct UnwindingTo(usize);

impl Landing {
    pub(crate) const fn new() -> Landing {
        Landing { _has_an_address: 0 }
    }

    pub(crate) fn catch(&self, f: impl FnOnce()) -> Option<std::thread::Result<()>> {
        let r = catch_unwind(AssertUnwindSafe(f));
        match r.as_ref().err().and_then(|p| p.downcast_ref()) {
            Some(UnwindingTo(at)) if *at == std::ptr::from_ref(self).addr() => None,
            Some(_) => r.map_or_else(|p| resume_unwind(p), |()| unreachable!()),
            None => Some(r),
        }
    }

    pub(crate) unsafe fn land(&self) -> ! {
        self.unwind_to()
    }

    pub(crate) fn unwind_to(&self) -> ! {
        resume_unwind(Box::new(UnwindingTo(std::ptr::from_ref(self).addr())))
    }
}
