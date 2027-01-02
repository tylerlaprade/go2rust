package plain

import (
	"strings"
	"testing"
)

func TestPathsMadeFromText(t *testing.T) {
	const names = `for _,name:=range []string{"a","b"}{`
	const read = `file,err:=os.Open(name);if err!=nil{return};defer file.Close();`
	const lines = `lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(lines.Text())};if err:=lines.Err();err!=nil{fmt.Println(err)}`
	const written = `if _,err:=file.WriteString("b");err!=nil{fmt.Println(err)}`
	for _, test := range []struct{ name, code, want string }{
		{"opened", `func show(name string){file,err:=os.Open(name);if err!=nil{fmt.Println(err);return};defer file.Close()};func main(){show("a")}`, `fs::File::open(name)`},
		{"a field", `type game struct{path string};func (g game) show(){file,err:=os.Open(g.path);if err!=nil{fmt.Println(err);return};defer file.Close()};func main(){game{"a"}.show()}`, `fs::File::open(&self.path)`},
		{"joined", `func main(){` + names + `if err:=os.WriteFile("data/"+name+".json",[]byte("b"),0644);err!=nil{fmt.Println(err)}}}`, `write_file(&("data/".to_string() + name + ".json"), b"b", 0o644)`},
		{"made by Sprintf", `func main(){path:=fmt.Sprintf("data/%v.json",len(os.Args));if err:=os.WriteFile(path,[]byte("b"),0644);err!=nil{fmt.Println(err)}}`, `write_file(&path, b"b", 0o644)`},
		{"one folder and why not", `func create(path string)error{err:=os.Mkdir(path,0755);if err!=nil{return err};return nil};func main(){if err:=create("a");err!=nil{fmt.Println(err)}}`, `create_folder(path, 0o755, false)?;`},
		{"removed and why not", `func main(){` + names + `if err:=os.Remove(name);err!=nil{fmt.Println(err)}}}`, `if let Err(err) = remove(name) {`},
		{"removed from a list", `func main(){list:=[]string{"a"};for i:=range list{if err:=os.Remove(list[i]);err!=nil{fmt.Println(err)}}}`, `remove(`},
		{"an argument picked by a call, removed and why not", `func at()int{fmt.Println("at");return 1};func main(){if err:=os.Remove(os.Args[at()]);err!=nil{fmt.Println(err)}}`, `if let Err(err) = remove(&env::args_os().nth(`},
		{"joined as a path", `func show(name string){file,err:=os.Open(filepath.Join("data",name));if err!=nil{fmt.Println(err);return};defer file.Close()};func main(){show("a")}`, `fs::File::open(&join(`},
		{"a zero byte", `func main(){if err:=os.Remove("a\x00b");err!=nil{fmt.Println(err)}}`, `if let Err(err) = remove("a\u{0}b") {`},
		{"read", `func show(name string){` + read + lines + `};func main(){show("a")}`, `scan_lines(&file)`},
		{"read later", `func show(name string){` + read + `name="b";` + lines + `};func main(){show("a")}`, `scan_lines(&file)`},
		{"read under a joined name", `func show(name string){file,err:=os.Open("data/"+name);if err!=nil{return};defer file.Close();` + lines + `};func main(){show("a")}`, `scan_lines(&file)`},
		{"read under a name from a call", `func at()string{fmt.Println("at");return "a"};func main(){file,err:=os.Open(at());if err!=nil{return};defer file.Close();` + lines + `}`, `scan_lines(&file)`},
		{"read later under an argument picked by a call", `func at()int{fmt.Println("at");return 1};func main(){file,err:=os.Open(os.Args[at()]);if err!=nil{return};defer file.Close();` + lines + `}`, `scan_lines(&file)`},
		{"read after another file is opened", `func show(name string){` + read + `other,failed:=os.Open("b");if failed!=nil{return};defer other.Close();` + lines + `};func main(){show("a")}`, `scan_lines(&file)`},
		{"read later without its error", `func show(name string){` + read + `fmt.Println();lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(lines.Text())}};func main(){show("a")}`, `let Ok(file) = fs::File::open(name) else`},
		{"written to", `func save(name string){file,err:=os.Create(name);if err!=nil{return};defer file.Close();name="c";` + written + `};func main(){save("a")}`, `if let Err(err) = file.write_all(b"b") {`},
		{"written to under a name that's hidden", `func main(){name:=filepath.Dir(os.Getenv("A"));file,err:=os.Create(name);if err!=nil{return};defer file.Close();if len(os.Args)>1{name:="b";fmt.Println(name);` + written + `}}`, `if let Err(err) = file.write_all(b"b") {`},
		{"written to under a name of its own", `func main(){name:=filepath.Dir(os.Getenv("A"));file,err:=os.Create(name);if err!=nil{return};defer file.Close();` + written + `}`, `if let Err(err) = file.write_all(b"b") {`},
		{"written to under a name used elsewhere", `func other(){name:="b";fmt.Println(name)};func main(){other();name:=filepath.Dir(os.Getenv("A"));file,err:=os.Create(name);if err!=nil{return};defer file.Close();` + written + `}`, `if let Err(err) = file.write_all(b"b") {`},

		{"joined, removed and why not", `func main(){` + names + `if err:=os.Remove("data/"+name);err!=nil{fmt.Println(err)}}}`, `if let Err(err) = remove(&("data/".to_string() + name)) {`},
		{"joined, one folder and why not", `func main(){` + names + `if err:=os.Mkdir("data/"+name,0755);err!=nil{fmt.Println(err)}}}`, `if let Err(err) = create_folder(`},
		{"from a call, removed and why not", `func at()string{return fmt.Sprintf("%d",len(os.Args))};func main(){if err:=os.Remove(at());err!=nil{fmt.Println(err)}}`, `if let Err(err) = remove(&at()) {`},
		{"picked by a call, removed and why not", `func at()int{fmt.Println("at");return 0};func main(){list:=[]string{"a"};if err:=os.Remove(list[at()]);err!=nil{fmt.Println(err)}}`, `if let Err(err) = remove(&list[`},
		{"text outside UTF-8", `func main(){os.Remove("a\xff");fmt.Println()}`, ""},
		{"a file's line", `func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){os.Remove(lines.Text())}}`, ""},
		{"a file's line, joined", `func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){line:=lines.Text();os.Remove("data/"+line)}}`, ""},
		{"a typed line", `func main(){line,_:=bufio.NewReader(os.Stdin).ReadString('\n');os.Remove(line)}`, ""},
		{"a whole file", `func main(){text,err:=os.ReadFile("a");if err!=nil{return};os.Remove(string(text))}`, ""},
		{"every argument", `func main(){for _,name:=range os.Args[1:]{os.Remove(name)}}`, ""},
		{"an argument, joined", `func main(){os.Remove("data/"+os.Args[1])}`, ""},
		{"a variable of the system, joined", `func main(){os.Remove(os.Getenv("A")+".txt")}`, ""},
		{"asked if it's missing", `func show(name string){if _,err:=os.Stat(name);os.IsNotExist(err){fmt.Println("none")}};func main(){show("a")}`, `fs::metadata(name).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)`},
	} {
		t.Run(test.name, func(t *testing.T) { writes(t, test.code, test.want) })
	}
}

func TestFolderErrorsPassThroughWithoutByteConversion(t *testing.T) {
	out := Emit(checked(t, `package main;import("fmt";"os");func create(path string)error{return os.MkdirAll(path,0755)};func main(){if err:=create("a");err!=nil{fmt.Println(err)}}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if text := rendered(out); strings.Contains(text, "Vec<u8>") || !strings.Contains(text, "create_folder(path, 0o755, true)?;") {
		t.Error(text)
	}
}

func TestReportingAFileErrorDoesNotRepeatThePathCall(t *testing.T) {
	out := Emit(checked(t, `package main
import ("fmt";"os")
func choose(n int)int{fmt.Println("choose");return n}
func main(){if err:=os.Remove(os.Args[choose(1)]);err!=nil{fmt.Println(err)}}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if text := out.Files[0].Rust; strings.Count(text, "choose(1)") != 1 || strings.Count(text, "env::args_os()") != 1 {
		t.Error(text)
	}
}

func TestFileErrorsUseTheHandleWithoutSavingThePath(t *testing.T) {
	writesForms(t, map[string]expectedText{
		"scan after changing the name": {
			source: `import ("bufio";"os")
func main(){name:="a";file,err:=os.Open(name);if err!=nil{return};defer file.Close();name="b";lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(lines.Text())};if err:=lines.Err();err!=nil{fmt.Println(name,err)}}`,
			want: []string{"fs::File::open(&name)", "scan_lines(&file)", "if let Some(err) = &lines.error"},
			not:  []string{"file_path", "file_error("},
		},
		"write after changing the name": {
			source: `import "os"
func main(){name:="a";file,err:=os.Create(name);if err!=nil{return};defer file.Close();name="b";if _,err:=file.WriteString("x");err!=nil{fmt.Println(name,err)}}`,
			want: []string{"fs::File::create(&name)", `if let Err(err) = file.write_all(b"x")`},
			not:  []string{"file_path", "file_error("},
		},
	})
}

func TestOpeningPathsUsesTheSystemError(t *testing.T) {
	const shown = `if err!=nil{fmt.Println("open:",err);return};defer file.Close()}`
	for _, test := range []struct{ name, code string }{
		{"an argument", `func main(){file,err:=os.Open(os.Args[1]);` + shown},
		{"fixed text", `func main(){file,err:=os.Open("a");` + shown},
		{"a variable of the system", `func main(){file,err:=os.Open(os.Getenv("A"));` + shown},
		{"a fixed zero byte", `func main(){file,err:=os.Open("a\x00");` + shown},
		{"text", `func show(name string){file,err:=os.Open(name);` + shown + `;func main(){show("a")}`},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, `package main;import("fmt";"os");`+test.code))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			if text := rendered(out); !strings.Contains(text, "fs::File::open(") || !strings.Contains(text, `println!("open: {err}")`) || len(out.Helpers) != 0 {
				t.Error(text)
			}
		})
	}
}
