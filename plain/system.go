package plain

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"go/types"
	"os"
	"path/filepath"
	"runtime"
	"slices"
	"strconv"
	"strings"

	"go2rust/rules"
)

func errorMessages(system, arch string) ([]string, error) {
	root := os.Getenv("GOROOT")
	if root == "" {
		root = runtime.GOROOT()
	}
	path := filepath.Join(root, "src", "syscall", "zerrors_"+system+"_"+arch+".go")
	f, err := parser.ParseFile(token.NewFileSet(), path, nil, parser.SkipObjectResolution)
	if err != nil {
		return nil, err
	}
	for n := range ast.Preorder(f) {
		spec, ok := n.(*ast.ValueSpec)
		if !ok || len(spec.Names) != 1 || spec.Names[0].Name != "errors" || len(spec.Values) != 1 {
			continue
		}
		table, ok := spec.Values[0].(*ast.CompositeLit)
		if !ok {
			break
		}
		var messages []string
		for _, item := range table.Elts {
			kv, ok := item.(*ast.KeyValueExpr)
			if !ok {
				return nil, fmt.Errorf("expected a numbered error in %s", path)
			}
			code, err := strconv.Atoi(types.ExprString(kv.Key))
			if err != nil || code < len(messages) || code > 65535 {
				return nil, fmt.Errorf("unexpected error number in %s", path)
			}
			text, err := strconv.Unquote(types.ExprString(kv.Value))
			if err != nil {
				return nil, err
			}
			messages = append(messages, make([]string, code+1-len(messages))...)
			messages[code] = text
		}
		if len(messages) > 0 {
			return messages, nil
		}
	}
	return nil, fmt.Errorf("missing system errors in %s", path)
}

func systemErrors() (string, error) {
	var out strings.Builder
	out.WriteString(systemError)
	for _, target := range []struct{ goOS, rustOS string }{{"darwin", "macos"}, {"linux", "linux"}} {
		x86, err := errorMessages(target.goOS, "amd64")
		if err != nil {
			return "", err
		}
		arm, err := errorMessages(target.goOS, "arm64")
		if err != nil {
			return "", err
		}
		if len(arm) < len(x86) || !slices.Equal(x86, arm[:len(x86)]) {
			return "", fmt.Errorf("the first %d %s system errors differ by processor", len(x86), target.goOS)
		}
		fmt.Fprintf(&out, "\n#[cfg(target_os = %q)]\nconst MESSAGES: &[&str] = &[\n", target.rustOS)
		for i, text := range arm {
			if i >= len(x86) {
				out.WriteString("#[cfg(target_arch = \"aarch64\")]\n")
			}
			fmt.Fprintf(&out, "%s,\n", rules.TextLiteral(text))
		}
		out.WriteString("];\n")
	}
	return out.String(), nil
}

const systemError = `
pub(crate) fn message(error: &std::io::Error) -> String {
    match error.raw_os_error() {
        Some(code) => description(code),
        None => error.to_string(),
    }
}

#[cfg(unix)]
fn description(code: i32) -> String {
    match MESSAGES.get(code as usize) {
        Some(text) if !text.is_empty() => (*text).to_owned(),
        _ => format!("errno {code}"),
    }
}

#[cfg(windows)]
fn description(code: i32) -> String {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn FormatMessageW(flags: u32, source: *const (), code: u32, language: u32,
                          out: *mut u16, size: u32, args: *const ()) -> u32;
    }
    const FROM_SYSTEM: u32 = 0x1000;
    const IGNORE_INSERTS: u32 = 0x0200;
    const ARGUMENT_ARRAY: u32 = 0x2000;
    const US_ENGLISH: u32 = 0x0409;
    let mut text = [0; 300];
    for language in [US_ENGLISH, 0] {
        let n = unsafe {
            FormatMessageW(FROM_SYSTEM | IGNORE_INSERTS | ARGUMENT_ARRAY, std::ptr::null(),
                           code as u32, language, text.as_mut_ptr(), text.len() as u32, std::ptr::null())
        };
        if n != 0 {
            return String::from_utf16_lossy(&text[..n as usize]).trim_end_matches(['\r', '\n']).to_owned();
        }
    }
    format!("winapi error #{}", code as u32)
}
`
