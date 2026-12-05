package main

import (
	"fmt"
	"strings"
)

// syscall is a native-tier package (see docs/stdlib_boundary.md): its
// functions are provided in hand-written Rust, with Go's exact shapes, and
// the source-tier packages above it call them. These are the calls time
// makes to find the local time zone: syscall.Getenv("TZ"), then Open, Read,
// Seek and Close on /etc/localtime. A file descriptor is the operating
// system's own, so the calls keep no table: each borrows the descriptor as a
// std::fs::File for the one operation.

// writeSyscallNativeFunction writes syscall's funcName when it is one of the
// native functions, and reports whether it did.
func writeSyscallNativeFunction(out *strings.Builder, funcName string, fn externalPackageStubFunction) bool {
	switch funcName {
	case "getenv":
		if fn.ParamCount != 1 || len(fn.ReturnTypes) != 2 {
			return false
		}
		writeSyscallGetenv(out, fn)
	case "open":
		if fn.ParamCount != 3 || len(fn.ReturnTypes) != 2 {
			return false
		}
		writeSyscallOpen(out, fn)
	case "read":
		if fn.ParamCount != 2 || len(fn.ReturnTypes) != 2 {
			return false
		}
		writeSyscallRead(out, fn)
	case "seek":
		if fn.ParamCount != 3 || len(fn.ReturnTypes) != 2 {
			return false
		}
		writeSyscallSeek(out, fn)
	case "close":
		if fn.ParamCount != 1 || len(fn.ReturnTypes) != 1 {
			return false
		}
		writeSyscallClose(out, fn)
	default:
		return false
	}
	return true
}

func externalStubBorrowMutExpr(expr string) string {
	if NeedsConcurrentWrapper() {
		return expr + ".lock().unwrap()"
	}
	return expr + ".borrow_mut()"
}

// writeSyscallArgHelpers writes, inside a function, the readers of its
// arguments: a call site passes a value either bare or in its cell.
func writeSyscallArgHelpers(out *strings.Builder, ints bool, strs bool) {
	if ints {
		out.WriteString("        fn __go_int(__v: &dyn std::any::Any) -> i64 {\n")
		for _, intType := range []string{"i64", "i32", "u32", "u64", "usize", "isize", "u8", "u16", "i8", "i16"} {
			fmt.Fprintf(out, "            if let Some(__n) = __v.downcast_ref::<%s>() { return *__n as i64; }\n", intType)
			fmt.Fprintf(out, "            if let Some(__c) = __v.downcast_ref::<%s>() { return %s.as_ref().map(|__n| *__n as i64).unwrap_or(0); }\n", wrappedExternalStubType(intType), externalStubBorrowExpr("__c"))
		}
		out.WriteString("            panic!(\"syscall: expected an integer argument\")\n")
		out.WriteString("        }\n")
	}
	if strs {
		out.WriteString("        fn __go_string(__v: &dyn std::any::Any) -> String {\n")
		out.WriteString("            if let Some(__s) = __v.downcast_ref::<String>() { return __s.clone(); }\n")
		out.WriteString("            if let Some(__s) = __v.downcast_ref::<&'static str>() { return __s.to_string(); }\n")
		fmt.Fprintf(out, "            if let Some(__c) = __v.downcast_ref::<%s>() { return %s.as_ref().cloned().unwrap_or_default(); }\n", wrappedExternalStubType("String"), externalStubBorrowExpr("__c"))
		out.WriteString("            panic!(\"syscall: expected a string argument\")\n")
		out.WriteString("        }\n")
	}
}

// writingExternalTypeStubs is the set of type stubs of the crate whose
// package stubs writeExternalPackageStubs is writing.
var writingExternalTypeStubs map[string]bool

// syscallErrnoErrorExpr is the error value of the io::Error named err: the
// Errno of its OS error code, which callers compare with syscall.ENOENT and
// the rest. Without the Errno type in the crate, nothing can compare with
// one, and the io::Error is the error.
func syscallErrnoErrorExpr(err string) string {
	payload := rustErrorFromValueFor("std::error::Error", NeedsConcurrentWrapper(), err)
	if writingExternalTypeStubs["syscall_Errno"] {
		payload = rustErrorFromValueFor("std::error::Error", NeedsConcurrentWrapper(), "syscall_Errno("+err+".raw_os_error().unwrap_or(5) as usize)")
	}
	return GetOuterWrapperType() + "::new(" + externalStubInnerWrapperType() + "::new(Some(" + payload + ")))"
}

func syscallNoErrorExpr() string {
	return GetOuterWrapperType() + "::new(" + externalStubInnerWrapperType() + "::new(None))"
}

func writeSyscallSignature(out *strings.Builder, name string, fn externalPackageStubFunction) {
	out.WriteString("    pub fn ")
	out.WriteString(name)
	out.WriteString("<")
	for i := 0; i < fn.ParamCount; i++ {
		if i > 0 {
			out.WriteString(", ")
		}
		fmt.Fprintf(out, "T%d: 'static", i)
	}
	out.WriteString(">(")
	for i := 0; i < fn.ParamCount; i++ {
		if i > 0 {
			out.WriteString(", ")
		}
		fmt.Fprintf(out, "_arg%d: T%d", i, i)
	}
	out.WriteString(") -> ")
	writeExternalStubReturnType(out, fn.ReturnTypes)
	out.WriteString(" {\n")
}

// syscall.Getenv(key) (value string, found bool).
func writeSyscallGetenv(out *strings.Builder, fn externalPackageStubFunction) {
	writeSyscallSignature(out, "getenv", fn)
	writeSyscallArgHelpers(out, false, true)
	out.WriteString("        match std::env::var_os(__go_string(&_arg0)) {\n")
	fmt.Fprintf(out, "            Some(__value) => (%s, true),\n", wrappedExternalStubExpr("String", "__value.to_string_lossy().into_owned()"))
	fmt.Fprintf(out, "            None => (%s, false),\n", wrappedExternalStubExpr("String", "String::new()"))
	out.WriteString("        }\n")
	out.WriteString("    }\n")
}

// syscall.Open(path string, mode int, perm uint32) (fd int, err error), with
// Linux's flag values.
func writeSyscallOpen(out *strings.Builder, fn externalPackageStubFunction) {
	writeSyscallSignature(out, "open", fn)
	writeSyscallArgHelpers(out, true, true)
	out.WriteString("        use std::os::unix::fs::OpenOptionsExt;\n")
	out.WriteString("        use std::os::fd::IntoRawFd;\n")
	out.WriteString("        let __path = __go_string(&_arg0);\n")
	out.WriteString("        let __mode = __go_int(&_arg1);\n")
	out.WriteString("        let __access = __mode & 3;\n")
	out.WriteString("        let mut __options = std::fs::OpenOptions::new();\n")
	out.WriteString("        __options.read(__access == 0 || __access == 2).write(__access == 1 || __access == 2).custom_flags((__mode & !3) as i32).mode(__go_int(&_arg2) as u32);\n")
	out.WriteString("        match __options.open(__path) {\n")
	fmt.Fprintf(out, "            Ok(__file) => (__file.into_raw_fd() as i64, %s),\n", syscallNoErrorExpr())
	fmt.Fprintf(out, "            Err(__err) => (-1, %s),\n", syscallErrnoErrorExpr("__err"))
	out.WriteString("        }\n")
	out.WriteString("    }\n")
}

// syscall.Read(fd int, p []byte) (n int, err error) reads into p's elements,
// which the caller's slice shares.
func writeSyscallRead(out *strings.Builder, fn externalPackageStubFunction) {
	writeSyscallSignature(out, "read", fn)
	writeSyscallArgHelpers(out, true, false)
	out.WriteString("        use std::io::Read;\n")
	out.WriteString("        use std::os::fd::FromRawFd;\n")
	out.WriteString("        let __fd = __go_int(&_arg0);\n")
	fmt.Fprintf(out, "        let __buf = (&_arg1 as &dyn std::any::Any).downcast_ref::<%s>().expect(\"syscall.Read: expected a []byte\");\n", wrappedExternalStubType("Vec<u8>"))
	fmt.Fprintf(out, "        let mut __guard = %s;\n", externalStubBorrowMutExpr("__buf"))
	out.WriteString("        let mut __empty: [u8; 0] = [];\n")
	out.WriteString("        let __bytes: &mut [u8] = match __guard.as_mut() { Some(__slice) => __slice.as_mut_slice(), None => &mut __empty };\n")
	out.WriteString("        let mut __file = std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(__fd as i32) });\n")
	out.WriteString("        match __file.read(__bytes) {\n")
	fmt.Fprintf(out, "            Ok(__n) => (__n as i64, %s),\n", syscallNoErrorExpr())
	fmt.Fprintf(out, "            Err(__err) => (-1, %s),\n", syscallErrnoErrorExpr("__err"))
	out.WriteString("        }\n")
	out.WriteString("    }\n")
}

// syscall.Seek(fd int, offset int64, whence int) (off int64, err error).
func writeSyscallSeek(out *strings.Builder, fn externalPackageStubFunction) {
	writeSyscallSignature(out, "seek", fn)
	writeSyscallArgHelpers(out, true, false)
	out.WriteString("        use std::io::Seek;\n")
	out.WriteString("        use std::os::fd::FromRawFd;\n")
	out.WriteString("        let __offset = __go_int(&_arg1);\n")
	out.WriteString("        let __from = match __go_int(&_arg2) {\n")
	out.WriteString("            0 => std::io::SeekFrom::Start(__offset as u64),\n")
	out.WriteString("            1 => std::io::SeekFrom::Current(__offset),\n")
	out.WriteString("            _ => std::io::SeekFrom::End(__offset),\n")
	out.WriteString("        };\n")
	out.WriteString("        let mut __file = std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(__go_int(&_arg0) as i32) });\n")
	out.WriteString("        match __file.seek(__from) {\n")
	fmt.Fprintf(out, "            Ok(__off) => (__off as i64, %s),\n", syscallNoErrorExpr())
	fmt.Fprintf(out, "            Err(__err) => (-1, %s),\n", syscallErrnoErrorExpr("__err"))
	out.WriteString("        }\n")
	out.WriteString("    }\n")
}

// syscall.Close(fd int) error.
func writeSyscallClose(out *strings.Builder, fn externalPackageStubFunction) {
	writeSyscallSignature(out, "close", fn)
	writeSyscallArgHelpers(out, true, false)
	out.WriteString("        use std::os::fd::FromRawFd;\n")
	out.WriteString("        drop(unsafe { std::fs::File::from_raw_fd(__go_int(&_arg0) as i32) });\n")
	fmt.Fprintf(out, "        %s\n", syscallNoErrorExpr())
	out.WriteString("    }\n")
}
