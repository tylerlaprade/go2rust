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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                rust_files(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                found.push(path);
            }
        }
    }

    fn reaches_a_thread_directly(text: &str) -> bool {
        text.split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| word == "thread_local" || word == "LocalKey")
    }

    #[test]
    fn only_this_file_reaches_a_thread_directly() {
        for refused in ["std::thread_local! {", "::std::thread_local!(", "#[thread_local]", "std::thread::LocalKey<u8>"] {
            assert!(reaches_a_thread_directly(refused), "{refused}");
        }
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        rust_files(&src, &mut files);
        let direct: Vec<_> = files.into_iter().filter(|f| reaches_a_thread_directly(&fs::read_to_string(f).unwrap())).collect();
        assert_eq!(direct, [src.join("this_thread.rs")], "a goroutine can change threads: declare the state with this_thread!");
    }
}
