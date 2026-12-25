use std::cell::Cell;
use std::sync::atomic::{compiler_fence, Ordering};
use std::thread::{AccessError, LocalKey};

pub(crate) struct ThisThread<T: 'static>(pub(crate) &'static LocalKey<T>);

impl<T: 'static> ThisThread<T> {
    #[inline(never)]
    pub(crate) fn try_with<R>(&self, f: impl FnOnce(&T) -> R) -> Result<R, AccessError> {
        let result = self.0.try_with(f);
        compiler_fence(Ordering::SeqCst);
        result
    }

    pub(crate) fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.try_with(f).expect("go2rust: a thread's state used after the thread ended")
    }
}

impl<T: Copy + 'static> ThisThread<Cell<T>> {
    #[inline(always)]
    pub(crate) fn get_from_a_function_never_inlined(&self) -> T {
        let value = self.0.get();
        compiler_fence(Ordering::SeqCst);
        value
    }

    pub(crate) fn get(&self) -> T {
        self.with(Cell::get)
    }

    pub(crate) fn set(&self, value: T) {
        self.with(|held| held.set(value))
    }
}

macro_rules! this_thread {
    () => {};
    ($(#[$attribute:meta])* static $name:ident: $t:ty = const $init:block; $($rest:tt)*) => {
        $(#[$attribute])*
        static $name: $crate::this_thread::ThisThread<$t> = {
            ::std::thread_local! {
                static KEY: $t = const $init;
            }
            $crate::this_thread::ThisThread(&KEY)
        };
        this_thread! { $($rest)* }
    };
    ($(#[$attribute:meta])* static $name:ident: $t:ty = $init:expr; $($rest:tt)*) => {
        $(#[$attribute])*
        static $name: $crate::this_thread::ThisThread<$t> = {
            ::std::thread_local! {
                static KEY: $t = $init;
            }
            $crate::this_thread::ThisThread(&KEY)
        };
        this_thread! { $($rest)* }
    };
}

#[expect(unused_macros)]
macro_rules! thread_local {
    ($($declared:tt)*) => {
        compile_error!("a goroutine can change threads: declare the state with this_thread!");
    };
}
