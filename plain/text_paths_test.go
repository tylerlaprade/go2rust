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
		{"opened", `func show(name string){file,err:=os.Open(name);if err!=nil{fmt.Println(err);return};defer file.Close()};func main(){show("a")}`, `open_file(name)`},
		{"a field", `type game struct{path string};func (g game) show(){file,err:=os.Open(g.path);if err!=nil{fmt.Println(err);return};defer file.Close()};func main(){game{"a"}.show()}`, `open_file(&self.path)`},
		{"joined", `func main(){` + names + `if err:=os.WriteFile("data/"+name+".json",[]byte("b"),0644);err!=nil{fmt.Println(err)}}}`, `write_file(&("data/".to_string() + name + ".json"), b"b", 0o644)`},
		{"made by Sprintf", `func main(){path:=fmt.Sprintf("data/%v.json",len(os.Args));if err:=os.WriteFile(path,[]byte("b"),0644);err!=nil{fmt.Println(err)}}`, `write_file(&path, b"b", 0o644)`},
		{"one folder and why not", `func create(path string)error{err:=os.Mkdir(path,0755);if err!=nil{return err};return nil};func main(){if err:=create("a");err!=nil{fmt.Println(err)}}`, `create_folder(path, 0o755).map_err(|error| file_error("mkdir", path, &error))?;`},
		{"removed and why not", `func main(){` + names + `if err:=os.Remove(name);err!=nil{fmt.Println(err)}}}`, `remove(name).map_err(|error| file_error("remove", name, &error))`},
		{"removed from a list", `func main(){list:=[]string{"a"};for i:=range list{if err:=os.Remove(list[i]);err!=nil{fmt.Println(err)}}}`, `remove(`},
		{"an argument picked by a call, removed and why not", `func at()int{fmt.Println("at");return 1};func main(){if err:=os.Remove(os.Args[at()]);err!=nil{fmt.Println(err)}}`, `let result = at();`},
		{"joined as a path", `func show(name string){file,err:=os.Open(filepath.Join("data",name));if err!=nil{fmt.Println(err);return};defer file.Close()};func main(){show("a")}`, `open_file(&join(`},
		{"a zero byte", `func main(){if err:=os.Remove("a\x00b");err!=nil{fmt.Println(err)}}`, `file_error("remove", "a\u{0}b", &error)`},
		{"read", `func show(name string){` + read + lines + `};func main(){show("a")}`, `scan_lines(&file, name)`},
		{"read later", `func show(name string){` + read + `name="b";` + lines + `};func main(){show("a")}`, `scan_lines(&file, &file_path)`},
		{"read under a joined name", `func show(name string){file,err:=os.Open("data/"+name);if err!=nil{return};defer file.Close();` + lines + `};func main(){show("a")}`, `scan_lines(&file, &file_path)`},
		{"read under a name from a call", `func at()string{fmt.Println("at");return "a"};func main(){file,err:=os.Open(at());if err!=nil{return};defer file.Close();` + lines + `}`, `scan_lines(&file, &file_path)`},
		{"read later under an argument picked by a call", `func at()int{fmt.Println("at");return 1};func main(){file,err:=os.Open(os.Args[at()]);if err!=nil{return};defer file.Close();` + lines + `}`, `scan_lines(&file, env::args_os().nth(result as usize).unwrap())`},
		{"read after another file is opened", `func show(name string){` + read + `other,failed:=os.Open("b");if failed!=nil{return};defer other.Close();` + lines + `};func main(){show("a")}`, `scan_lines(&file, &file_path)`},
		{"read later without its error", `func show(name string){` + read + `fmt.Println();lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(lines.Text())}};func main(){show("a")}`, `let Ok(file) = open_file(name) else`},
		{"written to", `func save(name string){file,err:=os.Create(name);if err!=nil{return};defer file.Close();name="c";` + written + `};func main(){save("a")}`, `file_error("write", &file_path, &error)`},
		{"written to under a name that's hidden", `func main(){name:=filepath.Dir(os.Getenv("A"));file,err:=os.Create(name);if err!=nil{return};defer file.Close();if len(os.Args)>1{name:="b";fmt.Println(name);` + written + `}}`, `file_error("write", &file_path, &error)`},
		{"written to under a name of its own", `func main(){name:=filepath.Dir(os.Getenv("A"));file,err:=os.Create(name);if err!=nil{return};defer file.Close();` + written + `}`, `file_error("write", &name, &error)`},
		{"written to under a name used elsewhere", `func other(){name:="b";fmt.Println(name)};func main(){other();name:=filepath.Dir(os.Getenv("A"));file,err:=os.Create(name);if err!=nil{return};defer file.Close();` + written + `}`, `file_error("write", &name, &error)`},

		{"joined, removed and why not", `func main(){` + names + `if err:=os.Remove("data/"+name);err!=nil{fmt.Println(err)}}}`, ""},
		{"joined, one folder and why not", `func main(){` + names + `if err:=os.Mkdir("data/"+name,0755);err!=nil{fmt.Println(err)}}}`, ""},
		{"from a call, removed and why not", `func at()string{return fmt.Sprint(len(os.Args))};func main(){if err:=os.Remove(at());err!=nil{fmt.Println(err)}}`, ""},
		{"picked by a call, removed and why not", `func at()int{fmt.Println("at");return 0};func main(){list:=[]string{"a"};if err:=os.Remove(list[at()]);err!=nil{fmt.Println(err)}}`, ""},
		{"text outside UTF-8", `func main(){os.Remove("a\xff");fmt.Println()}`, ""},
		{"a file's line", `func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){os.Remove(lines.Text())}}`, ""},
		{"a file's line, joined", `func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){line:=lines.Text();os.Remove("data/"+line)}}`, ""},
		{"a typed line", `func main(){line,_:=bufio.NewReader(os.Stdin).ReadString('\n');os.Remove(line)}`, ""},
		{"a whole file", `func main(){text,err:=os.ReadFile("a");if err!=nil{return};os.Remove(string(text))}`, ""},
		{"every argument", `func main(){for _,name:=range os.Args[1:]{os.Remove(name)}}`, ""},
		{"an argument, joined", `func main(){os.Remove("data/"+os.Args[1])}`, ""},
		{"a variable of the system, joined", `func main(){os.Remove(os.Getenv("A")+".txt")}`, ""},
		{"asked if it's missing", `func show(name string){if _,err:=os.Stat(name);os.IsNotExist(err){fmt.Println("none")}};func main(){show("a")}`, ""},
	} {
		t.Run(test.name, func(t *testing.T) { writes(t, test.code, test.want) })
	}
}

func TestPathsMadeFromTextKeepTheirErrorsAsText(t *testing.T) {
	out := Emit(checked(t, `package main;import("fmt";"os");func create(path string)error{return os.MkdirAll(path,0755)};func main(){if err:=create("a");err!=nil{fmt.Println(err)}}`))
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if text := rendered(out); strings.Contains(text, "Vec<u8>") || !strings.Contains(text, "create_folders(path, 0o755)?;") {
		t.Error(text)
	}
}

func TestOnlyAPathFromTextMayHoldAZeroByte(t *testing.T) {
	const shown = `if err!=nil{fmt.Println(err);return};defer file.Close()}`
	for _, test := range []struct {
		name, code string
		zero       bool
	}{
		{"an argument", `func main(){file,err:=os.Open(os.Args[1]);` + shown, false},
		{"fixed text", `func main(){file,err:=os.Open("a");` + shown, false},
		{"a variable of the system", `func main(){file,err:=os.Open(os.Getenv("A"));` + shown, false},
		{"a fixed zero byte", `func main(){file,err:=os.Open("a\x00");` + shown, true},
		{"text", `func show(name string){file,err:=os.Open(name);` + shown + `;func main(){show("a")}`, true},
		{"text beside an argument", `func show(name string){if err:=os.WriteFile(name,[]byte("a"),0600);err!=nil{fmt.Println(err)}};func main(){show("a");file,err:=os.Open(os.Args[1]);` + shown, true},
	} {
		t.Run(test.name, func(t *testing.T) {
			out := Emit(checked(t, `package main;import("fmt";"os");`+test.code))
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			helpers := out.Helpers["helpers.rs"]
			if !strings.Contains(helpers, "fn message(") {
				t.Fatal(helpers)
			}
			if got := strings.Contains(helpers, `"invalid argument"`); got != test.zero {
				t.Errorf("a zero byte is expected: %v, want %v\n%s", got, test.zero, helpers)
			}
		})
	}
}
