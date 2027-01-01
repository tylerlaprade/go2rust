package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strings"
)

func (k pathKind) fromSystem() bool { return k == systemText || k == systemFolder }

func (j *judge) comparesSystemText(b *ast.BinaryExpr) bool {
	if b.Op != token.EQL && b.Op != token.NEQ {
		return false
	}
	return j.pathKind(b.X) == systemText && j.TypesInfo.Types[b.Y].Value != nil ||
		j.pathKind(b.Y) == systemText && j.TypesInfo.Types[b.X].Value != nil
}

func (j *judge) textToWrite(x ast.Expr) ast.Expr {
	c, ok := x.(*ast.CallExpr)
	if !ok || !j.TypesInfo.Types[c.Fun].IsType() || !is(j.TypesInfo.TypeOf(c.Args[0]), types.IsString) {
		return nil
	}
	if list, ok := j.TypesInfo.TypeOf(c).(*types.Slice); !ok || !types.Identical(list.Elem(), types.Typ[types.Uint8]) {
		return nil
	}
	if write, ok := j.parents[c].(*ast.CallExpr); !ok || j.functionName(write) != "os.WriteFile" || write.Args[1] != c {
		return nil
	}
	return c.Args[0]
}

func (j *judge) namedFile(c *ast.CallExpr) {
	j.fixedPath(c.Args[0])
	j.handles[c] = true
	if name := j.functionName(c); name != "os.Lstat" {
		mode := c.Args[len(c.Args)-1]
		if k := j.TypesInfo.Types[mode].Value; k == nil || constant.Compare(k, token.GTR, constant.MakeInt64(0o777)) {
			j.no(mode, "the permission isn't written out, or is more than a permission")
		}
		for n := range ast.Preorder(mode) {
			if named, ok := n.(*ast.SelectorExpr); ok {
				j.handles[named.Sel] = true
			}
		}
		if name == "os.WriteFile" {
			if j.textToWrite(c.Args[1]) == nil {
				j.no(c.Args[1], "it writes bytes that aren't made from text there")
				return
			}
			conversion := c.Args[1].(*ast.CallExpr)
			for n := range ast.Preorder(conversion.Fun) {
				j.handles[n] = true
			}
			j.handles[conversion] = true
		}
	}
	if set, ok := j.parents[c].(*ast.AssignStmt); ok && len(set.Lhs) == 2 {
		j.handles[set.Lhs[0]] = true
	}
	err := j.testsFailure(c)
	if err == nil {
		return
	}
	if j.functionName(c) == "os.Lstat" {
		j.no(c, "it uses the reason why a file can't be looked up")
		return
	}
	if _, call := ast.Unparen(c.Args[0]).(*ast.CallExpr); call && j.functionName(c) == "os.Mkdir" {
		j.no(c, "the path is worked out again for its error")
	}
	j.pathErrors[err] = j.TypesInfo.Types[c.Args[0]].Value == nil
}

func (e *writer) environment(c *ast.CallExpr) string {
	if k := e.TypesInfo.Types[c.Args[0]].Value; k != nil {
		if name := constant.StringVal(k); name != "" && !strings.ContainsAny(name, "=\x00") {
			return e.library("env") + "::var_os(" + e.expr(c.Args[0]) + ").unwrap_or_default()"
		}
	}
	e.helpers["getenv"] = getenv
	return "getenv(" + e.ref(c.Args[0]) + ")"
}

func (e *writer) findFile(c *ast.CallExpr) string {
	e.helpers["lstat"] = lstat
	return e.unread(c, "lstat("+e.pathRef(c.Args[0])+")")
}

func (e *writer) createOneFolder(c *ast.CallExpr) string {
	e.helpers["create_folder"] = createFolder
	return e.unread(c, "create_folder("+e.pathRef(c.Args[0])+", "+e.permission(c.Args[1])+")")
}

func (e *writer) createFolders(c *ast.CallExpr) string {
	e.helpers["volume"] = pathVolume
	e.helpers["create_folder"] = createFolder
	e.helpers["letters"] = letters
	result, failed, failedLater := "std::io::Result<()>", "error", "error"
	if len(e.pathErrors) > 0 {
		e.namesFailedFile()
		result = "Result<(), " + e.fileErrors() + ">"
		failed = `file_error("mkdir", &folder.to_string_lossy(), &error)`
		failedLater = failed
		if e.bytePaths() {
			failed, failedLater = `file_error("mkdir", &folder, &error)`, `file_error("mkdir", folder, &error)`
		}
	}
	e.helpers["create_folders"] = strings.NewReplacer("RESULT", result, "FAILED", failed, "FAILURE", failedLater).Replace(createFolders)
	return e.unread(c, "create_folders("+e.pathRef(c.Args[0])+", "+e.permission(c.Args[1])+")")
}

func (e *writer) writeFile(c *ast.CallExpr) string {
	result, opened, failed := "std::io::Result<()>", writeOpened, ""
	if len(e.pathErrors) > 0 {
		result = "Result<(), " + e.fileErrors() + ">"
		failure := func(action string) string {
			if e.bytePaths() {
				e.namesFailedFile()
				return `file_error("` + action + `", path, &error)`
			}
			return `format!("` + action + ` {}: {}", path.display(), message(&error))`
		}
		opened = strings.Replace(writeOpenedOrWhy, "FAILED", failure("open"), 1)
		failed = "\n        .map_err(|error| " + failure("write") + ")"
	}
	e.helpers["write_file"] = strings.NewReplacer("RESULT", result, "OPENED", opened, "FAILED", failed).Replace(writeFile)
	return e.unread(c, "write_file("+e.pathRef(c.Args[0])+", "+e.asBytes(e.textToWrite(c.Args[1]), asReference)+", "+e.permission(c.Args[2])+")")
}

func (e *writer) fileErrors() string {
	e.helpers["message"] = errorMessage
	if e.bytePaths() {
		return "Vec<u8>"
	}
	return "String"
}

func (e *writer) namesFailedFile() {
	e.helpers["message"] = errorMessage
	e.helpers["file_error"] = fileError
	if e.bytePaths() {
		e.helpers["file_error"] = fileErrorBytes
	}
}

func (e *writer) permission(x ast.Expr) string {
	if name := e.constantNameAs(x, types.Typ[types.Uint32]); name != "" {
		return name
	}
	mode, _ := constant.Int64Val(e.TypesInfo.Types[x].Value)
	return fmt.Sprintf("0o%o", mode)
}

const getenv = `
pub(super) fn getenv(name: &str) -> std::ffi::OsString {
    if name.is_empty() || cfg!(unix) && name.contains('=') {
        return std::ffi::OsString::new();
    }
    std::env::var_os(name).unwrap_or_default()
}
`

const lstat = `
pub(super) fn lstat(path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
    use std::fs;
    let path = path.as_ref();
    if !cfg!(windows) {
        return fs::symlink_metadata(path).map(drop);
    }
    let found = if path.to_string_lossy().ends_with(std::path::is_separator) {
        fs::metadata(path)
    } else {
        fs::symlink_metadata(path)
    };
    found.map(drop).or_else(|_| fs::File::open(path).map(drop))
}
`

const createFolder = `
#[cfg(unix)]
pub(super) fn create_folder(path: impl AsRef<std::path::Path>, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(mode).create(path)
}

#[cfg(windows)]
pub(super) fn create_folder(path: impl AsRef<std::path::Path>, _mode: u32) -> std::io::Result<()> {
    std::fs::create_dir(path)
}
`

const createFolders = `
pub(super) fn create_folders(path: impl AsRef<std::ffi::OsStr>, mode: u32) -> RESULT {
    use std::{fs, io, path::is_separator};
    let path = to_letters(path.as_ref());
    let mut missing = Vec::new();
    let mut end = path.len();
    loop {
        let folder = from_letters(&path[..end]);
        let found = fs::metadata(&folder).map(|found| found.is_dir());
        if matches!(found, Ok(true)) {
            break;
        }
        if found.is_ok() || cfg!(windows) && fs::File::open(&folder).is_ok() {
            let error = io::Error::from_raw_os_error(if cfg!(windows) { 3 } else { 20 });
            return Err(FAILED);
        }
        missing.push(folder);
        let parent = path[..end]
            .trim_end_matches(is_separator)
            .rfind(is_separator)
            .unwrap_or(0);
        if parent <= volume(&path[..end]) {
            break;
        }
        end = parent;
    }
    for folder in missing.iter().rev() {
        if let Err(error) = create_folder(folder, mode)
            && !fs::symlink_metadata(folder).is_ok_and(|found| found.is_dir())
        {
            return Err(FAILURE);
        }
    }
    Ok(())
}
`

const writeFile = `
pub(super) fn write_file(
    path: impl AsRef<std::path::Path>,
    text: &[u8],
    mode: u32,
) -> RESULT {
    use std::io::Write;
    let path = path.as_ref();
    let mut options = std::fs::File::options();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, mode);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const READ_ONLY: u32 = 1;
        options.share_mode(3);
        options.attributes(if mode & 0o200 == 0 { READ_ONLY } else { 0 });
    }
OPENED
    file.write_all(text)FAILED
}
`

const writeOpened = `    let mut file = options.open(path)?;`

const writeOpenedOrWhy = `    let opened = if path.as_os_str().is_empty() {
        Err(std::io::Error::from_raw_os_error(2))
    } else {
        options.open(path)
    };
    let mut file = opened.map_err(|error| {
        let ends_in_backslash = path.as_os_str().as_encoded_bytes().ends_with(br"\");
        let error = if cfg!(windows) && path.is_dir() && !ends_in_backslash {
            std::io::Error::other("is a directory")
        } else {
            error
        };
        FAILED
    })?;`

const letters = `
fn to_letters(text: &std::ffi::OsStr) -> String {
    #[cfg(unix)]
    let units = std::os::unix::ffi::OsStrExt::as_bytes(text)
        .iter()
        .map(|byte| u16::from(*byte));
    #[cfg(windows)]
    let units = std::os::windows::ffi::OsStrExt::encode_wide(text);
    units
        .map(|unit| match u8::try_from(unit) {
            Ok(byte) if byte.is_ascii() => char::from(byte),
            _ => char::from_u32(0x10000 + u32::from(unit)).unwrap(),
        })
        .collect()
}

fn from_letters(text: &str) -> std::ffi::OsString {
    let units = text.chars().map(|letter| letter as u16);
    #[cfg(unix)]
    let text = std::os::unix::ffi::OsStringExt::from_vec(units.map(|unit| unit as u8).collect());
    #[cfg(windows)]
    let text = std::os::windows::ffi::OsStringExt::from_wide(&units.collect::<Vec<_>>());
    text
}
`

const folderOfSystemText = `
pub(super) fn folder_of(path: impl AsRef<std::ffi::OsStr>) -> std::path::PathBuf {
    from_letters(&folder(&to_letters(path.as_ref()))).into()
}
`
