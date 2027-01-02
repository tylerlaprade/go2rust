package plain

import (
	"go/ast"
	"go/constant"
	"go/types"
	"slices"
	"strconv"
	"strings"

	"go2rust/rules"
)

type libraryRule func(*writer, *ast.CallExpr) rustExpr
type callRule func(*writer, *ast.CallExpr) string

func callResult(rule callRule) libraryRule {
	return func(e *writer, c *ast.CallExpr) rustExpr { return atom(rule(e, c)) }
}

func libraryFunctions() map[string]libraryRule {
	return map[string]libraryRule{
		"net.IPNet.Contains":       callResult((*writer).networkCall),
		"net.IPNet.String":         callResult((*writer).networkCall),
		"net.IPMask.String":        callResult((*writer).networkCall),
		"net.ParseCIDR":            callResult((*writer).parseCIDR),
		"time.Sleep":               callResult((*writer).sleep),
		"crypto/rand.Int":          callResult((*writer).secureDraw),
		"math/big.Int.Int64":       callResult((*writer).drawValue),
		"math/rand.Rand.Intn":      callResult((*writer).draw),
		"math/rand.Intn":           callResult((*writer).draw),
		"math/rand.Float32":        callResult((*writer).drawFraction),
		"math/rand.New":            callResult((*writer).newGenerator),
		"math/rand.Seed":           callResult((*writer).seedNumbers),
		"os.Open":                  callResult((*writer).openFile),
		"bufio.NewReader":          callResult((*writer).newLineReader),
		"bufio.NewScanner":         callResult((*writer).newScanner),
		"bufio.Scanner.Scan":       callResult((*writer).scannedLine),
		"bufio.Scanner.Text":       callResult((*writer).scannedLine),
		"bufio.Scanner.Err":        callResult((*writer).scannedLine),
		"bufio.Reader.ReadString":  callResult((*writer).readLine),
		"io.ReadAll":               callResult((*writer).readAll),
		"os.ReadFile":              callResult((*writer).readFile),
		"os.Create":                callResult((*writer).openFile),
		"os.Getenv":                callResult((*writer).environment),
		"os.Lstat":                 callResult((*writer).findFile),
		"os.File.Stat":             callResult((*writer).askAboutFile),
		"os.Stat":                  callResult((*writer).askAboutFile),
		"io/fs.FileInfo.Size":      (*writer).fileSize,
		"io/fs.FileInfo.IsDir":     callResult((*writer).isFolder),
		"os.Mkdir":                 callResult((*writer).createFolders),
		"os.MkdirAll":              callResult((*writer).createFolders),
		"os.IsNotExist":            (*writer).isMissing,
		"os.WriteFile":             callResult((*writer).writeFile),
		"os.Remove":                callResult((*writer).removeFile),
		"bufio.NewWriter":          callResult((*writer).bufferedWriter),
		"bufio.Writer.WriteString": callResult((*writer).writeText),
		"bufio.Writer.Flush":       callResult((*writer).flush),
		"os.Executable":            callResult((*writer).ownPath),
		pathDir:                    callResult((*writer).folderOf),
		pathJoin:                   callResult((*writer).joinPath),
		"os.File.WriteString":      callResult((*writer).writeText),
		"os.File.Read":             callResult((*writer).readInput),
		"strings.Split":            callResult((*writer).split),
		"strings.SplitAfter":       callResult((*writer).splitAfter),
		"strings.Join":             callResult((*writer).join),
		"fmt.Scan":                 callResult((*writer).scanInput),
		"fmt.Scanln":               callResult((*writer).scanInput),
		"fmt.Print":                callResult((*writer).print),
		"errors.New":               callResult((*writer).errorNew),
		"errors.Is":                (*writer).errorIs,
		"fmt.Errorf":               callResult((*writer).errorWrap),
		"strconv.Atoi":             callResult((*writer).parseInt),
		"strconv.ParseInt":         callResult((*writer).parseSized),
		"sort.Slice":               callResult((*writer).sortSlice),
		"sort.SliceStable":         callResult((*writer).sortSlice),
		makeCommand:                callResult((*writer).command),
		runCommand:                 callResult((*writer).runCommand),
		"math.Log10":               callResult(methodCall("log10")),
		"math.Sqrt":                callResult(methodCall("sqrt")),
		"math.Abs":                 callResult(methodCall("abs")),
		"math.Ceil":                callResult(methodCall("ceil")),
		"math.Floor":               callResult(methodCall("floor")),
		"math.Trunc":               callResult(methodCall("trunc")),
		"strconv.Itoa":             callResult(methodCall("to_string")),
		"strings.ToUpper":          callResult(methodCall("to_ascii_uppercase")),
		"strings.ToLower":          callResult(methodCall("to_ascii_lowercase")),
		"strings.Repeat":           callResult((*writer).repeat),
		"strings.Replace":          callResult((*writer).replace),
		"strings.ReplaceAll":       callResult((*writer).replace),
		"strings.TrimPrefix":       callResult(cutEnd("strip_prefix")),
		"strings.TrimSuffix":       callResult(cutEnd("strip_suffix")),
		"os.Exit":                  callResult((*writer).exit),
		"strings.Contains":         callResult(predicate("contains")),
		"strings.HasPrefix":        callResult((*writer).startsWith),
		"strings.HasSuffix":        callResult((*writer).endsWith),
		"strings.TrimSpace":        callResult((*writer).trimSpace),
		"fmt.Printf":               callResult((*writer).printf),
		"fmt.Println":              callResult((*writer).println),
		"fmt.Fprint":               callResult((*writer).printError),
		"fmt.Fprintf":              callResult((*writer).printError),
		"fmt.Fprintln":             callResult((*writer).printError),
		"fmt.Sprintf":              callResult((*writer).sprintf),
		"log.SetFlags":             callResult((*writer).setsLog),
		"log.SetPrefix":            callResult((*writer).setsLog),
		"log.Print":                callResult((*writer).log),
		"log.Printf":               callResult((*writer).log),
		"log.Println":              callResult((*writer).log),
		"log.Fatal":                callResult((*writer).log),
		"log.Fatalf":               callResult((*writer).log),
		"log.Fatalln":              callResult((*writer).log),
		"log.Panic":                callResult((*writer).log),
		"log.Panicf":               callResult((*writer).log),
		"log.Panicln":              callResult((*writer).log),
	}
}

func (e *writer) exit(c *ast.CallExpr) string {
	x := c.Args[0]
	if k := e.TypesInfo.Types[x].Value; k != nil {
		n, _ := constant.Int64Val(constant.ToInt(k))
		if n == int64(int32(n)) && e.keepsAName(x) {
			return e.library("process") + "::exit(" + e.expr(x).cast("i32").code + ")"
		}
		return e.library("process") + "::exit(" + strconv.FormatInt(int64(int32(n)), 10) + ")"
	}
	return e.library("process") + "::exit(" + e.expr(x).cast("i32").code + ")"
}

func methodCall(name string) callRule {
	return func(e *writer, c *ast.CallExpr) string {
		return e.expr(c.Args[0]).method(name).code
	}
}

func predicate(name string) callRule {
	return func(e *writer, c *ast.CallExpr) string {
		return e.expr(c.Args[0]).method(name, e.ref(c.Args[1])).code
	}
}

func (e *writer) libraryCall(key string, c *ast.CallExpr) rustExpr {
	return e.functions[key](e, c)
}

type display struct {
	strings.Builder
	args    []string
	onLines bool
}

func (d *display) show(e *writer, x ast.Expr, form string) {
	if sum, ok := ast.Unparen(x).(*ast.BinaryExpr); ok && form == "{}" && e.TypesInfo.Types[x].Value != nil && is(e.typ(x), types.IsString) && e.namesAConstant(x) {
		d.show(e, sum.X, form)
		d.show(e, sum.Y, form)
		return
	}
	x = ast.Unparen(x)
	if c, ok := x.(*ast.CallExpr); ok && e.boxes.words[c] != nil {
		x = e.boxes.words[c]
	}
	if k := e.TypesInfo.Types[x].Value; k != nil && form == "{}" && !e.keepsAName(x) {
		switch k.Kind() {
		case constant.String:
			d.onLines = d.onLines || writtenOnLines(x)
			d.WriteString(braced(constant.StringVal(k)))
			return
		case constant.Bool, constant.Int:
			d.WriteString(k.ExactString())
			return
		}
	}
	if parts := e.parts(x); form == "{}" && e.numbered(parts) {
		for _, part := range parts {
			d.show(e, part, form)
		}
		return
	}
	if n := e.number(x); n != nil && form == "{}" {
		d.show(e, n, form)
		return
	}
	id, _ := x.(*ast.Ident)
	if _, text := e.pathErrors[e.TypesInfo.Uses[id]]; !text && failure(e.typ(x)) && e.holding(x).form != reference && !e.results.bound[e.TypesInfo.Uses[id]] {
		d.WriteString(form)
		d.args = append(d.args, e.describe(x))
		return
	}
	s := e.expr(x).code
	if form == "{:?}" && !e.characters[e.object(x)] {
		s = "char::from_u32(" + e.expr(x).cast("u32").code + ").unwrap_or(char::REPLACEMENT_CHARACTER)"
	}
	if words, _ := e.wordsOf(x); words != "" {
		s = words
	}
	if e.failure != nil && failure(e.typ(x)) {
		d.WriteString(form)
		d.args = append(d.args, e.failureText(s))
		return
	}
	if call, ok := x.(*ast.CallExpr); ok && e.byteLetter(call) {
		s = e.letter(call)
	} else if ok {
		if e.functionName(call) == "strconv.Itoa" {
			s = e.expr(call.Args[0]).code
		}
	}
	if id, ok := x.(*ast.Ident); ok && !strings.HasPrefix(s, "r#") && s != "_" {
		if v := e.TypesInfo.Uses[id]; s == e.rustName(v) {
			d.WriteString("{" + unmarked(s) + form[1:])
			return
		}
	}
	d.WriteString(form)
	d.args = append(d.args, s)
}

func (d *display) write(macro string) string {
	args := d.args
	if d.Len() != 0 || macro == "format" {
		format := rules.TextLiteral(d.String())
		if d.onLines {
			format = linesLiteral(d.String())
		}
		args = append([]string{format}, args...)
	}
	return macro + "!(" + strings.Join(args, ", ") + ")"
}

func (d *display) fixed() (string, bool) {
	return plainBraces.Replace(d.String()), len(d.args) == 0 && !strings.Contains(braces.Replace(d.String()), "{")
}

func (e *writer) println(c *ast.CallExpr) string {
	if parts := e.bytePrint(c); parts != nil {
		return e.writeBytes(parts, false)
	}
	return e.shown(c).write("println")
}

func (e *writer) eachVerb(args []ast.Expr, text func(string), value func(ast.Expr, string)) {
	format := constant.StringVal(e.TypesInfo.Types[args[0]].Value)
	args = args[1:]
	for {
		before, after, found := strings.Cut(format, "%")
		text(braced(before))
		if !found {
			return
		}
		m := verb.FindStringSubmatch("%" + after)
		format = after[len(m[0])-1:]
		if m[3] == "" {
			text("%")
			continue
		}
		if kind := e.wrongStringVerb(args[0], m[0]); kind != "" {
			text("%!s(" + kind + "=")
			value(args[0], "{}")
			text(")")
		} else {
			value(args[0], shape(m[1], m[2], m[3]))
		}
		args = args[1:]
	}
}

func (e *writer) pattern(args []ast.Expr) *display {
	d := &display{onLines: writtenOnLines(args[0])}
	e.eachVerb(args, func(s string) { d.WriteString(s) }, func(x ast.Expr, form string) { d.show(e, x, form) })
	return d
}

func (e *writer) patternBytes(args []ast.Expr) []string {
	var parts []string
	d := &display{}
	flush := func() {
		if d.Len() == 0 {
			return
		}
		if text, fixed := d.fixed(); fixed {
			parts = append(parts, bytesLiteral(text))
		} else {
			parts = append(parts, d.write("format")+".as_bytes()")
		}
		d = &display{}
	}
	e.eachVerb(args, func(s string) { d.WriteString(s) }, func(x ast.Expr, form string) {
		if !e.byteValue(x) {
			d.show(e, x, form)
			return
		}
		flush()
		parts = append(parts, e.byteParts(x, asReference)...)
	})
	flush()
	return parts
}

var braces, plainBraces = strings.NewReplacer("{{", "", "}}", ""), strings.NewReplacer("{{", "{", "}}", "}")

func (e *writer) printf(c *ast.CallExpr) string {
	s := constant.StringVal(e.TypesInfo.Types[c.Args[0]].Value)
	if s == "" {
		return ""
	}
	if slices.ContainsFunc(c.Args[1:], e.byteValue) {
		return e.writeBytes(e.patternBytes(c.Args), false)
	}
	return e.prompt(c, e.pattern(c.Args))
}

func (e *writer) prompt(c *ast.CallExpr, d *display) string {
	if line, ok := strings.CutSuffix(d.String(), "\n"); ok {
		d.Reset()
		d.WriteString(line)
		return d.write("println")
	}
	if e.lineFollows(c) {
		return d.write("print")
	}
	e.helpers["write"] = "use std::io::{self, Write};"
	return d.write("print") + ";\nio::stdout().flush().unwrap()"
}

func (e *writer) sprintf(c *ast.CallExpr) string {
	s := constant.StringVal(e.TypesInfo.Types[c.Args[0]].Value)
	if s == "" {
		return "String::new()"
	}
	return e.pattern(c.Args).write("format")
}
