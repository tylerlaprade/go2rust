package main

import (
	"fmt"
	"go/format"
	"path/filepath"
	"strings"
	"testing"
)

type integerType struct {
	name   string
	bits   int
	values []string
}

var integerTypes = []integerType{
	{"int", 64, []string{"-9223372036854775808", "-1", "0", "3", "9223372036854775807"}},
	{"int8", 8, []string{"-128", "-1", "0", "3", "127"}},
	{"int16", 16, []string{"-32768", "-1", "0", "3", "32767"}},
	{"int32", 32, []string{"-2147483648", "-1", "0", "3", "2147483647"}},
	{"int64", 64, []string{"-9223372036854775808", "-1", "0", "3", "9223372036854775807"}},
	{"uint", 64, []string{"0", "1", "3", "18446744073709551614", "18446744073709551615"}},
	{"uint8", 8, []string{"0", "1", "3", "254", "255"}},
	{"uint16", 16, []string{"0", "1", "3", "65534", "65535"}},
	{"uint32", 32, []string{"0", "1", "3", "4294967294", "4294967295"}},
	{"uint64", 64, []string{"0", "1", "3", "18446744073709551614", "18446744073709551615"}},
}

var (
	arithmetic  = []string{"+", "-", "*", "/", "%", "&", "|", "^", "&^"}
	comparisons = []string{"==", "!=", "<", "<=", ">", ">="}
)

func divides(op string) bool { return op == "/" || op == "%" }

type integerProgram struct {
	integerType
	functions strings.Builder
	calls     strings.Builder
	count     int
}

func (p *integerProgram) function(takes, call string, lines []string) {
	p.count++
	fmt.Fprintf(&p.functions, "func f%d(%s) {\nfmt.Println(%s)\n%s\n}\n\n", p.count, takes, call, strings.Join(lines, "\n"))
	loops := strings.Split(call, ", ")
	for _, name := range loops {
		fmt.Fprintf(&p.calls, "for _, %s := range values {\n", name)
	}
	fmt.Fprintf(&p.calls, "f%d(%s)\n%s\n", p.count, call, strings.Repeat("}\n", len(loops)))
}

func show(expression string) string {
	return fmt.Sprintf("fmt.Println(%q, %s)", expression, expression)
}

func showUnlessZero(divisor, expression string) string {
	return fmt.Sprintf("if %s != 0 {\n%s\n}", divisor, show(expression))
}

func showBinary(left, op, right string) string { return showWithin("%s", left, op, right) }

func showWithin(outside, left, op, right string) string {
	expression := fmt.Sprintf(outside, left+" "+op+" "+right)
	if divides(op) {
		return showUnlessZero(right, expression)
	}
	return show(expression)
}

func (p *integerProgram) operatorsInOperators() {
	for _, inner := range arithmetic {
		var lines []string
		for _, outer := range append(arithmetic, comparisons...) {
			lines = append(lines,
				showBinary("(a "+inner+" b)", outer, "c"),
				showBinary("c", outer, "(a "+inner+" b)"),
				showBinary("-a", outer, "b"), showBinary("a", outer, "-b"), showBinary("^a", outer, "b"), showBinary("a", outer, "^b"))
			if divides(outer) {
				lines = append(lines, showUnlessZero("c", "a "+inner+" b "+outer+" c"))
			} else {
				lines = append(lines, show("a "+inner+" b "+outer+" c"), show("c "+outer+" a "+inner+" b"))
			}
		}
		if divides(inner) {
			lines = append([]string{"if b == 0 {\nreturn\n}"}, lines...)
		}
		p.function("a, b, c "+p.name, "a, b, c", lines)
	}
}

func (p *integerProgram) constants() {
	for i, value := range p.values {
		var lines []string
		for _, constant := range []string{value, fmt.Sprint("untyped", i), fmt.Sprint("typed", i), "(" + value + " + 1 - 1)", p.name + "(" + value + ")"} {
			for _, op := range append(arithmetic, comparisons...) {
				if !divides(op) || value != "0" {
					lines = append(lines, show("a "+op+" "+constant), show("(a | 1) "+op+" "+constant))
				}
				lines = append(lines, showBinary(constant, op, "a"), showBinary(constant, op, "(a | 1)"))
			}
		}
		p.function("a "+p.name, "a", lines)
	}
}

func (p *integerProgram) shifts() {
	var lines []string
	for _, op := range []string{"<<", ">>"} {
		for _, places := range []string{"0", "1", fmt.Sprint(p.bits - 1), "one", "last", "(last - 1)", "uint8(last)"} {
			for _, x := range []string{"a", "-a", "^a", "(a << 1)", "(a >> 1)", p.name + "(len(list))", p.name + "(len(text))"} {
				lines = append(lines, show(x+" "+op+" "+places))
			}
			for _, inner := range arithmetic {
				lines = append(lines, showBinary("(a "+inner+" (b | 1))", op, places))
			}
			for _, outer := range append(arithmetic, comparisons...) {
				lines = append(lines, showBinary("(a "+op+" "+places+")", outer, "b"), showBinary("b", outer, "(a "+op+" "+places+")"))
			}
			lines = append(lines, "{\nx := a\nx "+op+"= "+places+"\nfmt.Println(x)\n}")
		}
	}
	p.function("a, b "+p.name, "a, b", append([]string{"list, text := []int{1, 2, 3}, \"seven77\""}, lines...))
}

func (p *integerProgram) conversions() {
	var lines []string
	for _, to := range integerTypes {
		lines = append(lines, show(to.name+"(a)"), show(to.name+"(-a)"), show(p.name+"("+to.name+"(a))"),
			show(to.name+"(a) << 1"), show(to.name+"(a) >> 1"), show("-"+to.name+"(a)"), show("^"+to.name+"(a)"))
		for _, op := range append(arithmetic, comparisons...) {
			lines = append(lines, showBinary(to.name+"(a)", op, to.name+"(b)"))
			if !divides(op) {
				lines = append(lines, show(to.name+"(a) "+op+" 3"), show("3 "+op+" "+to.name+"(a)"))
			}
		}
		for _, op := range arithmetic {
			lines = append(lines, showWithin(to.name+"(%s)", "a", op, "b"))
		}
	}
	for _, op := range comparisons {
		lines = append(lines, show("float64(a) "+op+" float64(b)"), show("float32(a) / 2 "+op+" float32(b) * 2"))
	}
	p.function("a, b "+p.name, "a, b", lines)
}

func (p *integerProgram) lengths() {
	lines := []string{"list, text, pair := []int{1, 2, 3}, \"seven77\", [2]int{1, 2}"}
	for _, length := range []string{"len(list)", "len(text)", "len(pair)"} {
		for _, op := range append(arithmetic, comparisons...) {
			lines = append(lines, showBinary("int(a)", op, length), show(length+" "+op+" 2"), show("100 "+op+" "+length), show(length+" "+op+" len(text)"),
				showBinary(length, op, "int(a)"), showBinary(p.name+"("+length+")", op, "a"), showBinary("a", op, p.name+"("+length+")"))
		}
		lines = append(lines, show(length+" << 1"), show(length+" >> 1"), show("-"+length), show("^"+length), show("strconv.Itoa("+length+")"), show("strconv.Itoa(-"+length+")"), show("strconv.Itoa("+length+" << 1)"))
	}
	for _, op := range arithmetic {
		lines = append(lines, showWithin("strconv.Itoa(%s)", "int(a)", op, "3"), showWithin("strconv.Itoa(int(%s)) + text", "a", op, "3"))
	}
	lines = append(lines, show("strconv.Itoa(-int(a))"), show("strconv.Itoa(^int(a))"), show("strconv.Itoa(int(-a))"), show("strconv.Itoa(-3)"), show("strconv.Itoa(3 - 7)"))
	for _, pattern := range []string{"%d", "%v", "%6d", "%-6d", "%06d", "%+d", "%+06d"} {
		lines = append(lines, fmt.Sprintf("fmt.Printf(\"%s|\\n\", a)", pattern), show(fmt.Sprintf("fmt.Sprintf(%q, -a)", pattern)))
	}
	p.function("a "+p.name, "a", lines)
}

func (p *integerProgram) updates() {
	var lines []string
	for _, place := range []string{"x", "list[1]", "array[1]", "ages[3]", "ages[9]", "pair.n"} {
		for _, op := range arithmetic {
			for _, by := range []string{"b", "a ^ b", "3", "typed4", p.name + "(len(list))"} {
				update := place + " " + op + "= " + by
				guarded := update
				if divides(op) {
					guarded = "if (" + by + ") != 0 {\n" + update + "\n}"
				}
				lines = append(lines, "{\nx, list, array, ages, pair := a, []"+p.name+"{1, a}, [2]"+p.name+"{1, a}, map[int]"+p.name+"{3: a}, holder{a}\n"+
					guarded+"\n"+place+"++\nfmt.Println("+fmt.Sprintf("%q", update)+", x, list[1], array[1], ages[3], ages[9], pair.n)\n"+place+"--\nfmt.Println("+place+")\n}")
			}
		}
	}
	p.function("a, b "+p.name, "a, b", lines)
}

func (p *integerProgram) source() string {
	var b strings.Builder
	fmt.Fprintf(&b, "package main\n\nimport (\n\"fmt\"\n\"strconv\"\n)\n\ntype holder struct{ n %s }\n\nconst (\none = 1\nlast = %d\n", p.name, p.bits-1)
	for i, value := range p.values {
		fmt.Fprintf(&b, "untyped%d = %s\ntyped%d %s = %s\n", i, value, i, p.name, value)
	}
	fmt.Fprintf(&b, ")\n\n%sfunc main() {\nvalues := [...]%s{%s}\n%s}\n", p.functions.String(), p.name, strings.Join(p.values, ", "), p.calls.String())
	return b.String()
}

func TestPlainIntegersDoWhatGoDoes(t *testing.T) {
	programs := map[string]string{}
	add := func(name, source string) {
		text, err := format.Source([]byte(source))
		if err != nil {
			t.Fatalf("%s: %v\n%s", name, err, source)
		}
		programs[name] = filepath.Join(t.TempDir(), "p_"+name)
		for file, content := range map[string]string{"main.go": string(text), "go.mod": "module example.org/p_" + name + "\n\ngo 1.27\n"} {
			if err := writeBelow(programs[name], file, []byte(content)); err != nil {
				t.Fatal(err)
			}
		}
	}
	for _, integer := range integerTypes {
		p := &integerProgram{integerType: integer}
		p.operatorsInOperators()
		p.constants()
		p.shifts()
		p.conversions()
		p.lengths()
		p.updates()
		add(integer.name, p.source())
		for name, op := range map[string]string{"divided": "/", "remainder": "%"} {
			add(name+"_by_zero_"+integer.name, fmt.Sprintf("package main\n\nimport \"fmt\"\n\nfunc by(a, b %s) { fmt.Println(a %s b) }\n\nfunc main() {\nby(7, 2)\nby(7, 0)\n}\n", integer.name, op))
		}
	}
	plainProgramsMatchGo(t, programs, "dev", "release")
}

func TestPlainBooleanSwitch(t *testing.T) {
	for name, body := range map[string]string{
		"or":   `b:=false;switch true||b{case false:println(1)}`,
		"less": `i:=1;switch i<2{case false:println(1)}`,
	} {
		t.Run(name, func(t *testing.T) {
			dir := writeModule(t, map[string]string{"go.mod": "module example.org/" + name + "\n\ngo 1.27\n", "main.go": "package main\nfunc main(){" + body + "}"})
			plainProgramsMatchGo(t, map[string]string{name: dir}, "dev")
		})
	}
}

func TestPlainExpressionPairs(t *testing.T) {
	var lines strings.Builder
	add := func(line string, args ...any) { fmt.Fprintf(&lines, line+"\n", args...) }
	numbers := []string{"a", "-a", "^a", "int(small)", "len(list)", "list[b]", "a << 1", "a >> 1", "number(a)"}
	for _, op := range arithmetic {
		numbers = append(numbers, "a "+op+" b")
	}
	for _, x := range numbers {
		for _, op := range append(arithmetic, comparisons...) {
			add("fmt.Println((%s) %s b)", x, op)
			if divides(op) {
				add("if %s != 0 { fmt.Println(b %s (%s)) }", x, op, x)
			} else {
				add("fmt.Println(b %s (%s))", op, x)
			}
		}
		add("fmt.Println(-(%[1]s), ^(%[1]s), int16(%[1]s), (%[1]s)<<1, (%[1]s)>>1, strconv.Itoa(%[1]s), number(%[1]s))", x)
		add("if %[1]s >= 0 && %[1]s < len(list){fmt.Println(list[%[1]s])}", x)
		add("for i:=range %s {fmt.Println(i)}", x)
		add("fmt.Println(len(strconv.Itoa(%[1]s)), math.Abs(float64(%[1]s)) > 2, strconv.Itoa(%[1]s)+strconv.Itoa(b))", x)
		add("if (%[1]s)!=0 { fmt.Println((a+b)/(%[1]s), (a-b)%%(%[1]s)) }", x)
	}
	flags := []string{"left", "!left", "left && right", "left || right", "left == right", "left != right", "flag(left)", "flags[b]"}
	for _, op := range comparisons {
		flags = append(flags, "a "+op+" b")
	}
	for _, x := range flags {
		for _, op := range []string{"&&", "||", "==", "!="} {
			add("fmt.Println((%[1]s) %[2]s right, right %[2]s (%[1]s))", x, op)
		}
		add("fmt.Println(!(%[1]s),flag(%[1]s))", x)
		for _, other := range []string{"", "default:fmt.Println(2)"} {
			add("switch %s {case false:fmt.Println(1);%s}", x, other)
			add("switch right {case %s:fmt.Println(1);%s}", x, other)
		}
	}
	for _, x := range []string{"word", "word+word", "strconv.Itoa(a)", "words[b]", "word+strconv.Itoa(b)"} {
		add("fmt.Println(len(%[1]s),%[1]s==word,word!=%[1]s,%[1]s+word,word+(%[1]s))", x)
		add("switch %s {case \"23\":fmt.Println(1);case \"33\":fmt.Println(2)}", x)
	}
	add("if (test{a}).more(b) {fmt.Println(a)}")
	add("switch flag(left) || right {case false:fmt.Println(1);case true:fmt.Println(2)}")
	src := `package main
import ("fmt";"strconv";"math")
type test struct{n int}
func (t test) more(x int)bool{return t.n>x}
func number(x int) int{return x+1}
func flag(x bool)bool{fmt.Println("call");return x}
func check(a,b int,small int8,left,right bool){
	list:=[]int{0,1,2,3}
	flags:=[]bool{true,false,true,false}
    word:=strconv.Itoa(a)
    words:=[]string{"a","b","c","d"}
` + lines.String() + `}
func main(){check(3,2,1,true,false);check(-4,1,-3,false,true);check(2,2,0,false,false);check(1,3,2,true,true)}`
	dir := writeModule(t, map[string]string{"go.mod": "module example.org/pairs\n\ngo 1.27\n", "main.go": src})
	plainProgramsMatchGo(t, map[string]string{"pairs": dir}, "dev", "release")
}
