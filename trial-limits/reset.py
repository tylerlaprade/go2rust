import pathlib

path = pathlib.Path("rt/src/platform/windows.rs")
text = path.read_text()
now = "    unsafe { WriteFile(GetStdHandle(STD_ERROR_HANDLE), report.as_ptr(), report.len() as u32, &mut 0, null_mut()) };\n"
assert text.count(now) == 1
path.write_text(text.replace(now, "    write_fd(2, report);\n"))
