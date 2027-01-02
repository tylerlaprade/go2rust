package plain

import (
	"fmt"
	"go/ast"
	"go/constant"
	"go/token"
	"go/types"
	"strconv"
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
	if j.functionName(c) == "os.Lstat" {
		j.asksAboutFile(c)
		return
	}
	j.handles[c] = true
	mode := c.Args[len(c.Args)-1]
	if k := j.TypesInfo.Types[mode].Value; k == nil || constant.Compare(k, token.GTR, constant.MakeInt64(0o777)) {
		j.no(mode, "the permission isn't written out, or is more than a permission")
	}
	for n := range ast.Preorder(mode) {
		if named, ok := n.(*ast.SelectorExpr); ok {
			j.handles[named.Sel] = true
		}
	}
	if j.functionName(c) == "os.WriteFile" {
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
	j.testsFailure(c)
}

func (e *writer) environment(c *ast.CallExpr) string {
	return e.library("env") + "::var_os(" + e.ref(c.Args[0]) + ").unwrap_or_default()"
}

func (e *writer) findFile(c *ast.CallExpr) string {
	return e.library("fs") + "::symlink_metadata(" + e.pathRef(c.Args[0]) + ")"
}

func (e *writer) createFolders(c *ast.CallExpr) string {
	recursive := e.functionName(c) == "os.MkdirAll"
	path := e.pathRef(c.Args[0])
	nameValue := e.TypesInfo.Types[c.Args[0]].Value
	nonempty := nameValue != nil && constant.StringVal(nameValue) != ""
	if mode, _ := constant.Int64Val(e.TypesInfo.Types[c.Args[1]].Value); mode == 0o777 && (!recursive || nonempty) {
		name := "create_dir"
		if recursive {
			name = "create_dir_all"
		}
		return e.library("fs") + "::" + name + "(" + path + ")"
	}
	e.helpers["create_folder"] = createFolder
	return "create_folder(" + path + ", " + e.permission(c.Args[1]) + ", " + strconv.FormatBool(recursive) + ")"
}

func (e *writer) writeFile(c *ast.CallExpr) string {
	args := e.pathRef(c.Args[0]) + ", " + e.asBytes(e.textToWrite(c.Args[1]), asReference)
	var call string
	if mode, _ := constant.Int64Val(e.TypesInfo.Types[c.Args[2]].Value); mode == 0o666 {
		call = e.library("fs") + "::write(" + args + ")"
	} else {
		e.helpers["write_file"] = writeFile
		call = "write_file(" + args + ", " + e.permission(c.Args[2]) + ")"
	}
	if _, ignored := e.parents[c].(*ast.ExprStmt); ignored {
		call += ".unwrap()"
	}
	return call
}

func (e *writer) permission(x ast.Expr) string {
	if name := e.constantNameAs(x, types.Typ[types.Uint32]); name.code != "" {
		return name.code
	}
	mode, _ := constant.Int64Val(e.TypesInfo.Types[x].Value)
	return fmt.Sprintf("0o%o", mode)
}

const createFolder = `
pub(super) fn create_folder(path: impl AsRef<std::path::Path>, _mode: u32, recursive: bool) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, _mode);
    let path = path.as_ref();
    builder.recursive(recursive && !path.as_os_str().is_empty()).create(path)
}
`

const writeFile = `
pub(super) fn write_file(path: impl AsRef<std::path::Path>, text: &[u8], mode: u32) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::File::options();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, mode);
    #[cfg(windows)]
    if mode & 0o200 == 0 {
        std::os::windows::fs::OpenOptionsExt::attributes(&mut options, 1);
    }
    options.write(true).create(true).truncate(true).open(path)?.write_all(text)
}
`
