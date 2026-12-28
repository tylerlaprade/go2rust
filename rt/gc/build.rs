fn main() {
    println!("cargo:rerun-if-changed=vendor");
    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let mut build = cc::Build::new();
    build.warnings(false).opt_level(3).debug(false).include("vendor/bdwgc/include");
    for file in std::fs::read_dir("vendor/bdwgc").expect("the collector's source") {
        let file = file.expect("the collector's source").path();
        if file.extension().is_some_and(|e| e == "c") {
            build.file(file);
        }
    }
    for name in [
        "ALL_INTERIOR_POINTERS",
        "NO_EXECUTE_PERMISSION",
        "GC_THREADS",
        "PARALLEL_MARK",
        "THREAD_LOCAL_ALLOC",
        "GC_GCJ_SUPPORT",
        "ENABLE_DISCLAIM",
        "JAVA_FINALIZATION",
        "GC_ATOMIC_UNCOLLECTABLE",
        "USE_MMAP",
        "USE_MUNMAP",
        "LARGE_CONFIG",
        "GC_NOT_DLL",
        "NDEBUG",
    ] {
        build.define(name, None);
    }
    if windows {
        for name in ["_CRT_SECURE_NO_DEPRECATE", "DONT_USE_USER32_DLL", "EMPTY_GETENV_RESULTS", "NO_MSGBOX_ON_ERROR", "CONSOLE_LOG", "NO_DEBUGGING", "GC_MISSING_EXECINFO_H", "NO_GETCONTEXT"] {
            build.define(name, None);
        }
        build.include("vendor/libatomic_ops/src");
    } else {
        for name in ["GC_BUILTIN_ATOMIC", "_REENTRANT", "HANDLE_FORK", "GC_ENABLE_SUSPEND_THREAD", "HAVE_DLADDR"] {
            build.define(name, None);
        }
        build.flag("-fno-strict-aliasing").flag("-fvisibility=hidden");
    }
    match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("linux") => {
            build.define("HAVE_DL_ITERATE_PHDR", None).define("_GNU_SOURCE", None).define("HAVE_PTHREAD_SETNAME_NP_WITH_TID", None);
        }
        Ok("macos") => {
            let oldest = if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64") { "11.0" } else { "10.12" };
            build.flag(format!("-mmacosx-version-min={oldest}"));
            build.define("HAVE_PTHREAD_SETNAME_NP_WITHOUT_TID", None).define("GC_NO_SIGSETJMP", None).define("NO_GETCONTEXT", None);
        }
        Ok("windows") => {}
        os => panic!("go2rust: the collector isn't built for {os:?} yet"),
    }
    build.compile("gc");
}
