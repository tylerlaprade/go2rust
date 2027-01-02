package plain

import (
	"strings"
	"testing"
)

func TestBufferedWriters(t *testing.T) {
	const open = `f,err:=os.Create("a");if err!=nil{return};defer f.Close();`
	const beside = `func out()string{e,err:=os.Executable();if err!=nil{panic(err)};return filepath.Join(filepath.Dir(e),"a")};`
	for _, test := range []struct{ name, before, code, want string }{
		{"no flush", "", open + `w:=bufio.NewWriter(f);w.WriteString("b")`, `let mut w = io::BufWriter::with_capacity(4096, &f); write_buffered(&mut w, b"b").unwrap(); }`},
		{"only a deferred flush", "", open + `w:=bufio.NewWriter(f);defer w.Flush()`, "let w = RefCell::new(io::BufWriter::with_capacity(4096, &f));"},
		{"only an explicit flush", "", open + `w:=bufio.NewWriter(f);w.Flush()`, "let mut w = io::BufWriter::with_capacity(4096, &f); w.flush().unwrap();"},
		{"both flushes", "", open + `w:=bufio.NewWriter(f);defer w.Flush();w.Flush()`, "defer(|| w.borrow_mut().flush().unwrap()); w.borrow_mut().flush().unwrap();"},
		{"a flush", "", open + `w:=bufio.NewWriter(f);w.WriteString("b");w.Flush()`, "w.flush().unwrap();"},
		{"a flush at the end", "", open + `w:=bufio.NewWriter(f);defer w.Flush();w.WriteString("b");if len(os.Args)>1{return}`, `defer(|| w.borrow_mut().flush().unwrap()); write_buffered(&mut w.borrow_mut(), b"b").unwrap();`},
		{"a flush's error", "", open + `w:=bufio.NewWriter(f);if err:=w.Flush();err!=nil{fmt.Println(err)}`, `if let Err(err) = w.flush() {`},
		{"a path from a call", beside, `f,err:=os.Create(out());if err!=nil{return};defer f.Close();w:=bufio.NewWriter(f);if _,err:=w.WriteString("b");err!=nil{fmt.Println(err)}`, `if let Err(err) = write_buffered(&mut w, b"b") {`},
		{"the file first", "", open + `f.WriteString("b");w:=bufio.NewWriter(f);w.WriteString("c");w.Flush()`, "io::BufWriter::with_capacity(4096, &f)"},
		{"the last bytes that fit", "", open + `w:=bufio.NewWriter(f);w.WriteString("b")`, "text.split_at(room)"},

		{"the file as well", "", open + `w:=bufio.NewWriter(f);f.WriteString("b");w.WriteString("c")`, ""},
		{"two writers", "", open + `w:=bufio.NewWriter(f);v:=bufio.NewWriter(f);w.WriteString("b");v.WriteString("c")`, ""},
		{"one flushed at the end and one not", "", `f,err:=os.Create("a");if err!=nil{return};defer f.Close();g,failed:=os.Create("b");if failed!=nil{return};defer g.Close();w:=bufio.NewWriter(f);defer w.Flush();v:=bufio.NewWriter(g);v.WriteString("c")`, "let mut v = io::BufWriter::with_capacity(4096, &g);"},
		{"a flush at the end that comes late", "", open + `w:=bufio.NewWriter(f);w.WriteString("b");defer w.Flush()`, "defer(|| w.borrow_mut().flush().unwrap());"},
		{"standard output", "", `w:=bufio.NewWriter(os.Stdout);w.WriteString("b");w.Flush()`, ""},
		{"the count", "", open + `w:=bufio.NewWriter(f);n,_:=w.WriteString("b");fmt.Println(n)`, ""},
		{"another name", "", open + `w:=bufio.NewWriter(f);v:=w;v.WriteString("b")`, ""},
		{"a writer passed on", `func put(w *bufio.Writer){w.WriteString("b")};`, open + `w:=bufio.NewWriter(f);put(w)`, ""},
	} {
		t.Run(test.name, func(t *testing.T) {
			var imports strings.Builder
			for _, path := range []string{"bufio", "fmt", "os", "path/filepath"} {
				if name := path[strings.LastIndex(path, "/")+1:]; strings.Contains(test.before+test.code, name+".") {
					imports.WriteString(`import "` + path + `";`)
				}
			}
			out := Emit(checked(t, "package main;"+imports.String()+test.before+"func main(){"+test.code+"}"))
			if test.want == "" {
				if len(out.Refusals) == 0 {
					t.Fatalf("it isn't refused:\n%s", out.Files[0].Rust)
				}
				return
			}
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			var text strings.Builder
			for _, f := range out.Files {
				text.WriteString(f.Rust)
			}
			for _, helper := range out.Helpers {
				text.WriteString(helper)
			}
			for _, unwanted := range []string{"struct Writer", "file_error(", "struct Context", "fn is_failure(", "fn same_failure(", "fn describe("} {
				if strings.Contains(text.String(), unwanted) {
					t.Errorf("unexpected %s in\n%s", unwanted, text.String())
				}
			}
			if !strings.Contains(onOneLine(text.String()), test.want) {
				t.Errorf("%s isn't in\n%s", test.want, text.String())
			}
		})
	}
}
