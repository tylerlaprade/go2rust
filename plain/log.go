package plain

import (
	"go/ast"
	"go/constant"
	"go/types"
	"regexp"
	"slices"
	"strings"

	"go2rust/rules"
)

const logLine = `
pub(super) fn log(text: &str) {
    let line = format!(LINE);
    eprint!("{line}");
}
`

const logMessage = `
pub(super) fn log_message(text: &str) {
    log(text.strip_suffix('\n').unwrap_or(text));
}
`

const logBytes = `
pub(super) fn log_bytes(parts: &[&[u8]]) {
    let text = parts.concat();
    let end: &[u8] = if text.ends_with(b"\n") { b"" } else { b"\n" };
    write_error(&[PREFIX, &text, end]);
}
`

var logs = []string{
	"log.Print", "log.Printf", "log.Println",
	"log.Fatal", "log.Fatalf", "log.Fatalln",
	"log.Panic", "log.Panicf", "log.Panicln",
}

func (j *judge) logs(x ast.Expr) bool {
	return slices.Contains(logs, j.functionName(x))
}

func (j *judge) neverReturns(x ast.Expr) bool {
	name := j.functionName(x)
	return name == "os.Exit" || j.builtin(x) == "panic" || strings.HasPrefix(name, "log.Fatal") || strings.HasPrefix(name, "log.Panic")
}

func (j *judge) logSettings() []*ast.CallExpr {
	var calls []*ast.CallExpr
	if j.Name != "main" {
		return nil
	}
	for _, f := range j.Syntax {
		for _, d := range f.Decls {
			d, ok := d.(*ast.FuncDecl)
			if !ok || d.Recv != nil || d.Name.Name != "main" || d.Body == nil {
				continue
			}
			for _, s := range d.Body.List {
				s, ok := s.(*ast.ExprStmt)
				if !ok {
					return calls
				}
				if name := j.functionName(s.X); name != "log.SetFlags" && name != "log.SetPrefix" {
					return calls
				}
				calls = append(calls, s.X.(*ast.CallExpr))
			}
		}
	}
	return calls
}

func (j *judge) logCall(c *ast.CallExpr, name string) {
	value := func() constant.Value { return j.TypesInfo.Types[c.Args[0]].Value }
	switch {
	case name == "SetFlags" || name == "SetPrefix":
		if !slices.Contains(j.logSettings(), c) {
			j.no(c, "log is changed after main has started")
		} else if k := value(); k == nil {
			j.no(c, "what log is set to isn't written out")
		} else if name == "SetFlags" && constant.Sign(k) != 0 {
			j.no(c, "log prints more than the text")
		} else if name == "SetPrefix" && strings.HasSuffix(constant.StringVal(k), "\n") {
			j.no(c, "log's prefix ends a line")
		}
	case strings.HasSuffix(name, "f"):
		j.prints(c, "Printf")
	default:
		j.prints(c, "Println")
	}
	if strings.HasPrefix(name, "Panic") {
		for _, x := range c.Args {
			if j.byteValue(x) {
				j.no(x, "file text may contain bytes outside UTF-8 here")
			}
		}
	}
}

func planLog(judges []*judge) string {
	timed, prefix := true, ""
	for _, j := range judges {
		for _, c := range j.logSettings() {
			k := j.TypesInfo.Types[c.Args[0]].Value
			if j.functionName(c) == "log.SetPrefix" && k != nil {
				prefix = constant.StringVal(k)
			} else {
				timed = false
			}
		}
	}
	if !timed {
		return prefix
	}
	for _, j := range judges {
		for _, f := range j.Syntax {
			for n := range ast.Preorder(f) {
				if c, ok := n.(*ast.CallExpr); ok && j.logs(c) {
					j.no(c, "log prints the local time")
				}
			}
		}
	}
	return prefix
}

func (e *writer) setsLog(*ast.CallExpr) string { return "" }

func (e *writer) log(c *ast.CallExpr) string {
	name := e.functionName(c)
	panics := strings.HasPrefix(name, "log.Panic")
	var code string
	switch {
	case slices.ContainsFunc(c.Args, e.byteValue):
		code = e.logsBytes(c)
	case panics:
		return e.logsPanic(c)
	default:
		code = e.logsText(c)
	}
	if strings.HasPrefix(name, "log.Fatal") {
		code += ";\n" + e.library("process") + "::exit(1)"
	}
	return code
}

func (e *writer) logWith(helper, text string) string {
	e.helpers["log"] = strings.Replace(logLine, "LINE", rules.TextLiteral(braced(e.logPrefix)+"{text}\n"), 1)
	if helper == "log_message" {
		e.helpers[helper] = logMessage
	}
	return helper + "(" + text + ")"
}

func (e *writer) logsText(c *ast.CallExpr) string {
	line := strings.HasSuffix(e.functionName(c), "ln")
	if x := e.onlyText(c); x != nil {
		if line {
			return e.logWith("log", e.ref(x))
		}
		return e.logWith("log_message", e.ref(x))
	}
	d := e.logged(c)
	helper := "log"
	if text, ended := strings.CutSuffix(d.String(), "\n"); ended && !line {
		d.Reset()
		d.WriteString(text)
	} else if !line && e.mayEndLine(c) {
		helper = "log_message"
	}
	if text, fixed := d.fixed(); fixed {
		return e.logWith(helper, rules.TextLiteral(text))
	}
	return e.logWith(helper, "&"+d.write("format"))
}

func (e *writer) logsPanic(c *ast.CallExpr) string {
	line := strings.HasSuffix(e.functionName(c), "ln")
	d := e.logged(c)
	if line {
		d.WriteString("\n")
	}
	if _, fixed := d.fixed(); fixed {
		return e.logsText(c) + ";\n" + d.write("panic")
	}
	message := "message"
	if e.taken(message) {
		message = e.temp(message)
	}
	helper, text := "log", d.write("format")
	if line || strings.HasSuffix(d.String(), "\n") || e.mayEndLine(c) {
		helper = "log_message"
	}
	ref := "&" + message
	if x := e.onlyText(c); x != nil && !line {
		text, ref = e.ref(x), message
		if e.borrowed(x) != owned && !e.lasts(x) {
			text, ref = e.value(x), "&"+message
		}
	}
	return "let " + message + " = " + text + ";\n" + e.logWith(helper, ref) + ";\npanic!(\"{" + message + "}\")"
}

func (e *writer) lasts(x ast.Expr) bool {
	if c, ok := ast.Unparen(x).(*ast.CallExpr); ok && e.functionName(c) == "strings.TrimSpace" {
		return e.lasts(c.Args[0])
	}
	return e.object(x) != nil || e.TypesInfo.Types[x].Value != nil || e.givesFixedText(e.looks, x)
}

func (e *writer) logsBytes(c *ast.CallExpr) string {
	var parts []string
	switch name := e.functionName(c); {
	case strings.HasSuffix(name, "f"):
		parts = e.patternBytes(c.Args)
	default:
		for i, x := range c.Args {
			if e.spaceBefore(c, i) {
				parts = append(parts, `b" "`)
			}
			parts = append(parts, e.byteParts(x, asReference)...)
		}
		if strings.HasSuffix(name, "ln") {
			parts = append(parts, `b"\n"`)
		}
	}
	e.writeBytes(nil, true)
	e.helpers["log_bytes"] = strings.Replace(logBytes, "PREFIX", bytesLiteral(e.logPrefix), 1)
	return "log_bytes(&[" + strings.Join(parts, ", ") + "])"
}

func (e *writer) logged(c *ast.CallExpr) *display {
	if strings.HasSuffix(e.functionName(c), "f") {
		return e.pattern(c.Args)
	}
	return e.shown(c)
}

func (e *writer) spaceBefore(c *ast.CallExpr, i int) bool {
	if i == 0 || e.builtin(c) == "print" {
		return false
	}
	args, text := e.printed(c), func(x ast.Expr) bool { return is(e.typ(x), types.IsString) }
	return e.endsLine(c) || !text(args[i-1]) && !text(args[i])
}

func (e *writer) printed(c *ast.CallExpr) []ast.Expr {
	if printsTo(e.functionName(c)) {
		return c.Args[1:]
	}
	return c.Args
}

func (e *writer) endsLine(c *ast.CallExpr) bool {
	return strings.HasSuffix(e.functionName(c)+e.builtin(c), "ln")
}

func (e *writer) shown(c *ast.CallExpr) *display {
	d := &display{}
	for i, x := range e.printed(c) {
		if e.spaceBefore(c, i) {
			d.WriteString(" ")
		}
		d.show(e, x, "{}")
	}
	return d
}

var onlyValue = regexp.MustCompile(`^%[sv]$`)

func (e *writer) onlyText(c *ast.CallExpr) ast.Expr {
	args := c.Args
	if strings.HasSuffix(e.functionName(c), "f") {
		if !onlyValue.MatchString(constant.StringVal(e.TypesInfo.Types[args[0]].Value)) {
			return nil
		}
		args = args[1:]
	}
	if len(args) != 1 || e.TypesInfo.Types[args[0]].Value != nil && !e.keepsAName(args[0]) || !is(e.typ(args[0]), types.IsString) {
		return nil
	}
	return args[0]
}

func (e *writer) mayEndLine(c *ast.CallExpr) bool {
	ends := false
	text := func(s string) { ends = ends && s == "" || strings.HasSuffix(s, "\n") }
	value := func(x ast.Expr, _ string) {
		k := e.TypesInfo.Types[x].Value
		switch {
		case k != nil && k.Kind() == constant.String:
			text(constant.StringVal(k))
		default:
			ends = is(e.typ(x), types.IsString) || failure(e.typ(x))
		}
	}
	if strings.HasSuffix(e.functionName(c), "f") {
		e.eachVerb(c.Args, text, value)
		return ends
	}
	for i, x := range c.Args {
		if e.spaceBefore(c, i) {
			text(" ")
		}
		value(x, "")
	}
	return ends
}
