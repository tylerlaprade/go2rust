package plain

import (
	"go/ast"
	"go/format"
	"slices"
	"strings"
	"testing"

	"go2rust/order"
)

const returnsErrors = `package main
import ("fmt";"errors")
func check(n int,name string)error{if n>1{return errors.New("big "+name)};return nil}
func half(n int)(int,error){if n%2!=0{return 0,fmt.Errorf("%d is odd",n)};return n/2,nil}
`

func TestReturnedErrors(t *testing.T) {
	for name, test := range map[string]struct{ body, want string }{
		"made from fixed text":        {`func f()error{return errors.New("no")};func main(){if err:=f();err!=nil{fmt.Println(err)}}`, `fn f() -> Result<(), Box<dyn Error>> { Err("no".into()) }`},
		"made from a pattern":         {`func main(){}`, `return Err(format!("{n} is odd").into());`},
		"a value and no error":        {`func main(){}`, `Ok(n / 2) }`},
		"passed straight on":          {`func f(n int)error{return check(n,"a")};func main(){_=f(1)}`, `{ check(n, "a") }`},
		"passed on after a check":     {`func f(n int)error{if err:=check(n,"a");err!=nil{return err};return nil};func main(){_=f(1)}`, `check(n, "a")?;`},
		"passed on with a value":      {`func f(n int)(int,error){h,err:=half(n);if err!=nil{return 0,err};return h+1,nil};func main(){f(1)}`, `let h = half(n)?;`},
		"an error used again":         {`func f(n int)(int,error){h,err:=half(n);if err!=nil{return 0,err};k,err:=half(h);if err!=nil{return 0,err};return h+k,nil};func main(){f(1)}`, `let h = half(n)?; let k = half(h)?;`},
		"passed on beside its own":    {`func f(n int)(int,error){h,err:=half(n);if err!=nil{return h,err};return h+1,nil};func main(){f(1)}`, `let h = half(n)?;`},
		"wrapped":                     {`func f(n int)error{if err:=check(n,"a");err!=nil{return fmt.Errorf("f: %w",err)};return nil};func main(){_=f(1)}`, `if let Err(err) = check(n, "a") { return Err(format!("f: {err}").into()); }`},
		"wrapped as text":             {`func f(n int)error{if err:=check(n,"a");err!=nil{return fmt.Errorf("f: %s",err)};return nil};func main(){_=f(1)}`, `return Err(format!("f: {err}").into());`},
		"dropped":                     {`func main(){check(1,"a")}`, `fn main() { check(1, "a"); }`},
		"dropped by name":             {`func main(){_,_=half(1)}`, `let _ = half(1);`},
		"only tested":                 {`func main(){if check(1,"a")!=nil{fmt.Println("bad")}}`, `if check(1, "a").is_err() {`},
		"only tested for none":        {`func main(){fmt.Println(check(1,"a")==nil)}`, `check(1, "a").is_ok()`},
		"never shown":                 {`func main(){h,err:=half(1);if err!=nil{fmt.Println("bad");return};fmt.Println(h)}`, `let Ok(h) = half(1) else {`},
		"shown":                       {`func main(){h,err:=half(1);if err!=nil{fmt.Println("bad:",err);return};fmt.Println(h)}`, `let h = match half(1) { Ok(value) => value, Err(err) => { println!("bad: {err}"); return; }`},
		"its text":                    {`func main(){if err:=check(1,"a");err!=nil{fmt.Println(err.Error())}}`, `if let Err(err) = check(1, "a") { println!("{err}"); }`},
		"its text kept":               {`func main(){if err:=check(1,"a");err!=nil{s:=err.Error();fmt.Println(len(s))}}`, `let s = err.to_string();`},
		"a value that changes":        {`func main(){if h,err:=half(1);err!=nil{fmt.Println(err)}else{h++;fmt.Println(h)}}`, `Ok(mut h) => {`},
		"a branch for each":           {`func main(){if h,err:=half(1);err!=nil{fmt.Println(err)}else{fmt.Println(h)}}`, `match half(1) { Err(err) => { println!("{err}"); } Ok(h) => { println!("{h}"); } }`},
		"set, then a branch for each": {`func main(){h,err:=half(1);if err!=nil{fmt.Println(err)}else{fmt.Println(h)};fmt.Println("end")}`, `match half(1) { Err(err) => { println!("{err}"); } Ok(h) => { println!("{h}"); } } println!("end");`},
		"set, then the value first":   {`func main(){h,err:=half(1);if err==nil{fmt.Println(h)}}`, `if let Ok(h) = half(1) {`},
		"the value first":             {`func main(){if h,err:=half(1);err==nil{fmt.Println(h)}}`, `if let Ok(h) = half(1) {`},
		"made from text it joins":     {`func f(a,b string)error{return errors.New(a+b)};func main(){_=f("a","b")}`, `{ Err(format!("{a}{b}").into()) }`},
		"a comment keeps the check":   {"func f(n int)error{if err:=check(n,\"a\");err!=nil{\n//why\nreturn err};return nil};func main(){_=f(1)}", `if let Err(err) = check(n, "a") {`},
		"a number beside its own":     {`func main(){n,err:=strconv.Atoi("1");if err!=nil{fmt.Println(err);return};h,err:=half(n);if err!=nil{fmt.Println(err);return};fmt.Println(h)}`, `let n = match "1".parse::<isize>() { Ok(value) => value, Err(err) => { println!("{err}"); return; } }`},
		"a number passed on":          {`func f(s string)(int,error){n,err:=strconv.Atoi(s);if err!=nil{return 0,err};return n*2,nil};func main(){f("1")}`, `let n = s.parse::<isize>()?;`},
		"a number returned":           {`func f(s string)(int,error){return strconv.Atoi(s)};func main(){f("1")}`, `{ s.parse::<isize>().map_err(|err| err.into()) }`},
		"reported then returned":      {`func f(s string)(int,error){n,err:=strconv.Atoi(s);if err!=nil{fmt.Println(err);return 0,err};return n,nil};func main(){f("1")}`, `return Err(err.into());`},
		"a number only tested":        {`func main(){if _,err:=strconv.Atoi("1\n");err!=nil{fmt.Println("bad")}}`, `.parse::<isize>().is_err() {`},
		"a number and a wrapper":      {`func f(s string)error{if _,err:=strconv.Atoi(s);err!=nil{return fmt.Errorf("size %s: %w",s,err)};return nil};func main(){f("1")}`, `if let Err(err) = s.parse::<isize>() { return Err(format!("size {s}: {err}").into()); }`},
		"tested beside a read":        {`func main(){l:=[]string{"a"};fmt.Println(l[0],check(1,l[0])==nil)}`, `let result = check(1, &l[0]); println!("{} {}", l[0], result.is_ok());`},
		"tested later":                {`func main(){a:=check(1,"a");b:=check(2,"b");fmt.Println(a==nil,b!=nil)}`, `println!("{} {}", a.is_ok(), b.is_err());`},
		"a call in an else if":        {`func main(){l:=[]int{2};if err:=check(0,"a");err!=nil{fmt.Println(err)}else if l[0]>len(fmt.Sprintf("%d",l[0])){fmt.Println("more")}}`, `if let Err(err) = check(0, "a") { println!("{err}"); } else {`},
		"dropped beside a call":       {`func pick()int{return 1};func two(a,b int)(int,error){if a>b{return 0,errors.New("no")};return b,nil};func main(){l:=[]int{2};_,_=two(l[0],pick())}`, `let result = pick(); let _ = two(l[0], result);`},
		"made from text in a header":  {`func f(all []string)error{if s:=all[0];s!=""{return errors.New(s)};return nil};func main(){_=f([]string{"a"})}`, `return Err(s.clone().into());`},
		"text from a header":          {`func f(all []string)(string,error){if s:=all[0];s!=""{return s,nil};return "",errors.New("no")};func main(){f([]string{"a"})}`, `return Ok(s.clone());`},
		"two errors, both shown":      {`func main(){l:=[]int{1};a,err:=half(l[0]);if err!=nil{fmt.Println(l[0],err);return};b,err:=half(a);if err!=nil{fmt.Println(err);return};fmt.Println(b)}`, `let b = match half(a) { Ok(value) => value, Err(err) => { println!("{err}"); return; } }`},
		"printed twice":               {`func main(){if err:=check(2,"a");err!=nil{fmt.Print(err,err,"\n")}}`, `println!("{err} {err}");`},
	} {
		t.Run(name, func(t *testing.T) {
			source := returnsErrors + test.body
			if strings.Contains(source, "strconv.") {
				source = strings.Replace(source, `"errors"`, `"errors";"strconv"`, 1)
			}
			out := Emit(checked(t, source))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			text := onOneLine(rendered(out))
			if !strings.Contains(text, test.want) {
				t.Errorf("%s isn't in\n%s", test.want, text)
			}
			if strings.Contains(text, "Failure") {
				t.Errorf("it has a second kind of error:\n%s", text)
			}
		})
	}
}

func TestRefusedReturnedErrors(t *testing.T) {
	for name, test := range map[string]struct{ body, why string }{
		"compared by identity":      {`var odd=errors.New("odd");func f()error{return odd};func main(){if err:=f();err==odd{fmt.Println("odd")}}`, "requires their identity"},
		"compared after a check":    {`var odd=errors.New("odd");func f()error{return odd};func main(){if err:=f();err!=nil{fmt.Println(err==odd)}}`, "requires their identity"},
		"a nil pointer as an error": {`type own struct{n int};func(o *own)Error()string{return "own"};func f()error{var o *own;return o};func main(){fmt.Println(f()!=nil,errors.New("a")!=nil)}`, "a user-defined value is stored as an error"},
		"a nil error as text":       {`func check(n int)error{if n>1{return errors.New("big")};return nil};func main(){err:=check(1);fmt.Printf("%s\n",err)}`, "it prints a error with %s"},
	} {
		t.Run(name, func(t *testing.T) {
			out := Emit(checked(t, "package main\nimport (\"fmt\";\"errors\")\n"+test.body))
			reasons := ""
			for _, why := range out.Refusals {
				reasons += why.Reason + "\n"
			}
			if !strings.Contains(reasons, test.why) {
				t.Errorf("no %q in\n%s", test.why, reasons)
			}
		})
	}
}

func TestANumbersErrorIsTheOnlyKind(t *testing.T) {
	for name, body := range map[string]string{
		"printed":     `if err!=nil{fmt.Println(err);return};fmt.Println(n)`,
		"its text":    `if err!=nil{fmt.Println(err.Error());return};fmt.Println(n)`,
		"stops":       `if err!=nil{panic(err)};fmt.Println(n)`,
		"only tested": `if err!=nil{fmt.Println("bad")}else{fmt.Println(n)}`,
	} {
		t.Run(name, func(t *testing.T) {
			define := "n,err:=strconv.Atoi(s);"
			if name == "only tested" {
				define, body = "", "if n,err:=strconv.Atoi(s);"+strings.TrimPrefix(body, "if ")
			}
			out := Emit(checked(t, "package main\nimport (\"fmt\";\"strconv\")\nfunc show(s string){"+define+body+"}\nfunc main(){show(\"4x\")}"))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			text := rendered(out)
			for _, old := range []string{"Failure", "Context", "wrap(", "fn atoi(", "invalid_syntax", "out_of_range", "Option<"} {
				if strings.Contains(text, old) {
					t.Errorf("%s is in\n%s", old, text)
				}
			}
		})
	}
}

func TestPrintPutsASpaceBetweenWhatIsNotText(t *testing.T) {
	for code, want := range map[string]string{
		`fmt.Print(n,n,"a",n,"b","c",true,n,"\n")`:  `println!("{n} {n}a{n}bctrue {n}");`,
		`fmt.Fprint(os.Stderr,n,n,"a",n,"b","c",n)`: `eprint!("{n} {n}a{n}bc{n}");`,
		`print(n,n,"a")`:   `eprint!("{n}{n}a");`,
		`println(n,"a",n)`: `eprintln!("{n} a {n}");`,
	} {
		out := Emit(checked(t, "package main\nimport (\"fmt\";\"os\")\nfunc main(){n:=len(os.Args);fmt.Println(n);"+code+"}"))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", code, out.Refusals)
		} else if text := onOneLine(rendered(out)); !strings.Contains(text, want) {
			t.Errorf("%s: missing %s: %s", code, want, text)
		}
	}
}

func TestAPackageIsPutBackAfterOrder(t *testing.T) {
	p := checked(t, `package main
import "fmt"
func pick() int { return 1 }
func two(a, b int) (int, int) { return b, a }
var all = []int{3}
var sum, _ = two(all[0], pick())
func main() {
	l := []int{2}
	var a, b = l[0], pick()
	l[0], a = two(l[0], pick())
	for i := 0; l[0] > pick(); i++ { l[0] = i }
	if x := l[0]; x > 9 { fmt.Println(x) } else if l[0] > pick() { fmt.Println(a, b) }
	switch l[0] { case pick(): fmt.Println(l[0], pick()) }
}`)
	written := func() string {
		var b strings.Builder
		if err := format.Node(&b, p.Fset, p.Syntax[0]); err != nil {
			t.Fatal(err)
		}
		return b.String()
	}
	before := written()
	started := func() []ast.Expr {
		var values []ast.Expr
		for _, in := range p.TypesInfo.InitOrder {
			values = append(values, in.Rhs)
		}
		return values
	}
	values := started()
	restore := restorePackage(p)
	order.Package(p.TypesInfo, p.Types, p.Syntax, nil)
	if written() == before || slices.Equal(started(), values) {
		t.Error("order changed no statement or no start value")
	}
	restore()
	if !slices.Equal(started(), values) {
		t.Error("a package variable still starts from the value order made")
	}
	if after := written(); after != before {
		t.Errorf("before:\n%s\nafter:\n%s", before, after)
	}
}
