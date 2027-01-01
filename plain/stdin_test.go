package plain

import (
	"go/importer"
	"go/types"
	"strings"
	"testing"
)

func TestReadsAByteFromStandardInput(t *testing.T) {
	for part, want := range map[string]string{
		"b[n:n+1]": "read_byte(&mut b[n as usize]);",
		"b[n:-^n]": "read_byte(&mut b[n as usize]);",
		"b[2:3]":   "read_byte(&mut b[2]);",
		"b[:1]":    "read_byte(&mut b[0]);",
	} {
		text := oneLine(t, "package main\nimport \"os\"\nfunc main(){var b [4]byte;n:=1;os.Stdin.Read("+part+");print(b[n]==65)}")
		if !strings.Contains(text, want) || !strings.Contains(text, "fn read_byte(byte: &mut u8)") || !strings.Contains(text, "if standard_input().read_exact(&mut read).is_ok() { *byte = read[0]; }") {
			t.Errorf("%s: missing %s: %s", part, want, text)
		}
	}
}

func TestMoreThanAByteOfInputIsRefused(t *testing.T) {
	for _, part := range []string{"b[:]", "b[:2]", "b[1:1]", "b[1:3]", "b[n:]", "b[n:m]", "b[n:m+1]", "b[n:n+2]", "b[n:n-1]", "b[n:-n]", "b[n:^n]", "b[k:k+1]", "b[f():f()+1]"} {
		whys := Check(checked(t, "package main\nimport \"os\"\nfunc f()int{return 1}\nfunc main(){var b [256]byte;n,m,k:=1,2,byte(3);_,_=m,k;os.Stdin.Read("+part+");print(b[n]==65)}"))
		if !strings.Contains(strings.Join(whys, "\n"), "more than one byte at a time") {
			t.Errorf("%s: %v", part, whys)
		}
	}
}

func TestStandardInputNeedsItsOwnArray(t *testing.T) {
	for _, code := range []string{
		"b:=[]byte{1,2};os.Stdin.Read(b)",
		"b:=[]byte{1,2};os.Stdin.Read(b[:1])",
		"var b [2]byte;n,_:=os.Stdin.Read(b[:]);_=n",
		"var b [2]byte;os.Stdin.Read(b[:1:2])",
		"var b [2]byte;os.Stdout.Read(b[:])",
	} {
		if len(Check(checked(t, "package main\nimport \"os\"\nfunc main(){"+code+"}"))) == 0 {
			t.Errorf("accepted %s", code)
		}
	}
}

func TestStandardInputIsScanned(t *testing.T) {
	const scan = `s:=bufio.NewScanner(os.Stdin);for s.Scan(){fmt.Println(s.Text())}`
	for _, tc := range []struct{ decls, body, why string }{
		{"", scan, ""},
		{"func f(){" + scan + "}", "f()", ""},
		{"func f(){" + scan + "}", "f();f()", "more than once"},
		{"func f(){" + scan + "}", "for range 2{f()}", "more than once"},
		{"func f(){" + scan + "}", "g:=f;g()", "more than once"},
		{"", "for range 2{" + scan + "}", "more than once"},
		{"", scan + ";{" + scan + "}", "in more than one place"},
		{"", scan + ";var n int;fmt.Scan(&n)", "in more than one place"},
		{"", scan + ";var b [2]byte;os.Stdin.Read(b[:1])", "in more than one place"},
		{"", scan + ";fmt.Println(os.Stdin!=nil)", "in more than one place"},
	} {
		whys := strings.Join(Check(checked(t, "package main\nimport (\"bufio\";\"fmt\";\"os\")\n"+tc.decls+"\nfunc main(){"+tc.body+"}")), "\n")
		if tc.why == "" && strings.Contains(whys, "standard input is read") || !strings.Contains(whys, tc.why) {
			t.Errorf("%s %s: %s", tc.decls, tc.body, whys)
		}
	}
}

func TestOneScannerAcrossPackages(t *testing.T) {
	for body, once := range map[string]bool{
		"lines.Read()":                        true,
		"lines.Read(); lines.Read()":          false,
		"for range 2 { lines.Read() }":        false,
		"lines.Read();var n int;fmt.Scan(&n)": false,
		"f:=lines.Read; f()":                  false,
	} {
		other := checked(t, `package lines
import ("os";"fmt";"bufio")
func Read(){ s:=bufio.NewScanner(os.Stdin);for s.Scan(){fmt.Println(s.Text())};if err:=s.Err();err!=nil{fmt.Println(err)} }`)
		main := checkedWith(t, types.Config{Importer: withPackage{importer.Default(), other.Types}}, `package main; import ("lines";"fmt");func main(){fmt.Println("start");`+body+"}")
		out := Emit(main, other)
		if (len(out.Refusals) == 0) != once {
			t.Errorf("%s: %v", body, out.Refusals)
		}
	}
}
