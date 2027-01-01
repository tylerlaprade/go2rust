package plain

import (
	"go/ast"
	"go/constant"
	"strings"
)

const errorMessage = `
fn message(error: &std::io::Error) -> String {
    let mut text = error.to_string();
    if let Some(end) = text.rfind(" (os error ") {
        text.truncate(end);
    }
    if cfg!(unix) && text[1..].starts_with(|c: char| c.is_ascii_lowercase()) {
        text[..1].make_ascii_lowercase();
    }
    text
}
`

var errorMessageOfText = strings.Replace(errorMessage, "text.truncate(end);\n", `text.truncate(end);
    } else if error.kind() == std::io::ErrorKind::InvalidInput {
        return "invalid argument".to_string();
`, 1)

func (j *judge) mayHoldZeroByte(path ast.Expr) bool {
	text := j.TypesInfo.Types[path].Value
	return !j.systemPath(path) && (text == nil || strings.Contains(constant.StringVal(text), "\x00"))
}

func (j *judge) namesFilesByText() bool {
	for _, f := range j.Syntax {
		for n := range ast.Preorder(f) {
			if c, ok := n.(*ast.CallExpr); ok && takesPath[j.functionName(c)] && j.mayHoldZeroByte(c.Args[0]) {
				return true
			}
		}
	}
	return false
}
