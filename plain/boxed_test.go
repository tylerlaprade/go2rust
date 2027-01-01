package plain

import (
	"strings"
	"testing"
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
		"dropped":                     {`func main(){check(1,"a")}`, `let _ = check(1, "a");`},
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
		"made from text in a header":  {`func f(all []string)error{if s:=all[0];s!=""{return errors.New(s)};return nil};func main(){_=f([]string{"a"})}`, `return Err(s.clone().into());`},
		"text from a header":          {`func f(all []string)(string,error){if s:=all[0];s!=""{return s,nil};return "",errors.New("no")};func main(){f([]string{"a"})}`, `return Ok(s.clone());`},
		"set, then the value first":   {`func main(){h,err:=half(1);if err==nil{fmt.Println(h)}}`, `if let Ok(h) = half(1) {`},
		"the value first":             {`func main(){if h,err:=half(1);err==nil{fmt.Println(h)}}`, `if let Ok(h) = half(1) {`},
		"made from text it joins":     {`func f(a,b string)error{return errors.New(a+b)};func main(){_=f("a","b")}`, `{ Err(format!("{a}{b}").into()) }`},
		"a comment keeps the check":   {"func f(n int)error{if err:=check(n,\"a\");err!=nil{\n//why\nreturn err};return nil};func main(){_=f(1)}", `if let Err(err) = check(n, "a") {`},
		"a number beside its own":     {`func main(){n,err:=strconv.Atoi("1");if err!=nil{fmt.Println(err);return};h,err:=half(n);if err!=nil{fmt.Println(err);return};fmt.Println(h)}`, `let n = match atoi("1") { Ok(value) => value, Err(err) => { println!("{err}"); return; } }`},
		"a number passed on":          {`func f(s string)(int,error){n,err:=strconv.Atoi(s);if err!=nil{return 0,err};return n*2,nil};func main(){f("1")}`, `let n = atoi(s)?;`},
		"a number returned":           {`func f(s string)(int,error){return strconv.Atoi(s)};func main(){f("1")}`, `{ atoi(s) }`},
		"a number only tested":        {`func main(){if _,err:=strconv.Atoi("1\n");err!=nil{fmt.Println("bad")}}`, `.parse::<isize>().is_err() {`},
		"a number and a wrapper":      {`func f(s string)error{if _,err:=strconv.Atoi(s);err!=nil{return fmt.Errorf("size %s: %w",s,err)};return nil};func main(){f("1")}`, `if let Err(err) = atoi(s) { return Err(format!("size {s}: {err}").into()); }`},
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
		"a nil pointer as an error": {`type own struct{n int};func(o *own)Error()string{return "own"};func f()error{var o *own;return o};func main(){fmt.Println(f()!=nil,errors.New("a")!=nil)}`, "no rule covers the type *main.own"},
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
			for _, old := range []string{"Failure", "Context", "wrap(", "invalid_syntax", "out_of_range", "Option<"} {
				if strings.Contains(text, old) {
					t.Errorf("%s is in\n%s", old, text)
				}
			}
		})
	}
}
