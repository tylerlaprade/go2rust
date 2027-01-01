package plain

import (
	"go/ast"
	"go/token"
	"regexp"
	"strings"
	"unicode"

	"go2rust/rules"
)

var (
	rawStart  = regexp.MustCompile(`^b?r(#*)"`)
	lineFades = regexp.MustCompile(`[ \t]\n`)
)

func rawText(rust string) string {
	start := rawStart.FindStringSubmatch(rust)
	if start == nil {
		return ""
	}
	closing := `"` + start[1]
	return rust[:len(start[0])+strings.Index(rust[len(start[0]):], closing)+len(closing)]
}

func isText(rust string) bool { return strings.HasPrefix(rust, `"`) || rawStart.MatchString(rust) }

func onSeveralLines(s string) bool { return strings.Contains(strings.TrimSuffix(s, "\n"), "\n") }

func writtenOnLines(x ast.Expr) bool {
	found := false
	ast.Inspect(x, func(n ast.Node) bool {
		if lit, ok := n.(*ast.BasicLit); ok && lit.Kind == token.STRING {
			found = found || lit.Value[0] == '`' && onSeveralLines(strings.Trim(lit.Value, "`"))
		}
		return !found
	})
	return found
}

func unseen(r rune) bool { return r != '\n' && r != '\t' && !unicode.IsPrint(r) }

func linesLiteral(s string) string {
	if !onSeveralLines(s) || strings.ContainsFunc(s, unseen) || lineFades.MatchString(s) {
		return rules.TextLiteral(s)
	}
	if !strings.ContainsAny(s, `"\`) {
		return `"` + s + `"`
	}
	hashes := ""
	for strings.Contains(s, `"`+hashes) {
		hashes += "#"
	}
	return "r" + hashes + `"` + s + `"` + hashes
}
