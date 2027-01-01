package plain

import (
	"strings"
	"testing"
)

func TestTextFromTheSystem(t *testing.T) {
	const at = `at:=os.Getenv("AT");`
	for _, test := range []struct{ name, code, want string }{
		{"a variable", `func main(){` + at + `fmt.Println(at)}`, `let at = env::var_os("AT").unwrap_or_default();`},
		{"nothing in it", `func main(){if os.Getenv("AT")==""{fmt.Println()}}`, `if env::var_os("AT").unwrap_or_default().is_empty() {`},
		{"something in it", `func main(){` + at + `if at!=""{fmt.Println()}}`, `if !at.is_empty() {`},
		{"a word in it", `func main(){if os.Getenv("AT")!="here"{fmt.Println()}}`, `if env::var_os("AT").unwrap_or_default() != "here" {`},
		{"a word first", `func main(){` + at + `if "here"==at{fmt.Println()}}`, `if "here" == at {`},
		{"a name that varies", `func main(){for _,name:=range []string{"A","B"}{fmt.Println(os.Getenv(name))}}`, `getenv(name)`},
		{"a function that returns it", `func at()string{return os.Getenv("AT")};func main(){fmt.Println(at())}`, `fn at() -> OsString {`},
		{"a copy", `func main(){` + at + `to:=at;fmt.Println(at,to)}`, `let to = at.clone();`},
		{"a path", `func main(){fmt.Println();os.Remove(os.Getenv("AT"))}`, `remove(env::var_os("AT").unwrap_or_default())`},
		{"its folder", `func main(){` + at + `fmt.Println(filepath.Dir(at))}`, `folder_of(&at)`},
		{"a folder returned", `func home()string{return filepath.Dir(os.Getenv("AT"))};func main(){fmt.Println(home())}`, `fn home() -> PathBuf {`},

		{"a name with an equals sign", `func main(){fmt.Println(os.Getenv("A=B"))}`, `getenv("A=B")`},
		{"no name", `func main(){fmt.Println(os.Getenv(""))}`, `getenv("")`},
		{"a new value", `func main(){` + at + `if at==""{at="here"};fmt.Println(at)}`, ""},
		{"two values compared", `func main(){fmt.Println(os.Getenv("A")==os.Getenv("B"))}`, ""},
		{"an order", `func main(){fmt.Println(os.Getenv("A")<"b")}`, ""},
		{"a sum", `func main(){fmt.Println(os.Getenv("A")+"b")}`, ""},
		{"a parameter", `func show(s string){fmt.Println(s)};func main(){show(os.Getenv("A"))}`, ""},
		{"a folder compared", `func main(){fmt.Println(filepath.Dir(os.Getenv("A"))=="b")}`, ""},
		{"a joined name", `func main(){fmt.Println(filepath.Join(os.Getenv("A"),"b"))}`, ""},
		{"a folder joined", `func main(){fmt.Println(filepath.Join(filepath.Dir(os.Getenv("A")),"b"))}`, ""},
		{"text or a variable", `func at(b bool)string{if b{return "a"};return os.Getenv("A")};func main(){fmt.Println(at(true))}`, ""},
		{"a path or a variable", `func at(b bool)string{if b{return filepath.Dir(os.Getenv("A"))};return os.Getenv("A")};func main(){fmt.Println(at(true))}`, ""},
	} {
		t.Run(test.name, func(t *testing.T) { writes(t, test.code, test.want) })
	}
}

func TestFoldersAndWholeFiles(t *testing.T) {
	const dir = `dir:=filepath.Dir(os.Getenv("AT"));`
	for _, test := range []struct{ name, code, want string }{
		{"one folder", dir + `if err:=os.Mkdir(dir,0755);err!=nil{fmt.Println("none")}`, `if create_folder(&dir, 0o755).is_err() {`},
		{"one folder and why not", dir + `if err:=os.Mkdir(dir,0755);err!=nil{fmt.Println(err)}`, `if let Err(err) = create_folder(&dir, 0o755).map_err(|error| file_error("mkdir", &dir, &error)) {`},
		{"one folder nobody checks", `os.Mkdir("a",os.ModePerm);fmt.Println()`, `let _ = create_folder("a", 0o777);`},
		{"one folder from a call and why not", `if err:=os.Mkdir(filepath.Dir(os.Getenv("AT")),0755);err!=nil{fmt.Println(err)}`, ""},
		{"one folder with a mode that isn't a permission", `os.Mkdir("a",os.ModeSticky|0755);fmt.Println()`, ""},
		{"something there", dir + `if _,err:=os.Lstat(dir);err!=nil{fmt.Println("none")}`, `if lstat(&dir).is_err() {`},
		{"a fixed name there", `if _,err:=os.Lstat("a");err!=nil{fmt.Println("none")}`, `if lstat("a").is_err() {`},
		{"folders", dir + `if err:=os.MkdirAll(dir,0755);err!=nil{fmt.Println("none")}`, `if create_folders(&dir, 0o755).is_err() {`},
		{"folders and why not", dir + `if err:=os.MkdirAll(dir,0755);err!=nil{fmt.Println(err)}`, `if let Err(err) = create_folders(&dir, 0o755) {`},
		{"folders nobody checks", `os.MkdirAll("a/b",os.ModePerm);fmt.Println()`, `let _ = create_folders("a/b", 0o777);`},
		{"folders from an argument", `if err:=os.MkdirAll(os.Args[1],0755);err!=nil{fmt.Println("none")}`, `if create_folders(&env::args_os().nth(1).unwrap(), 0o755).is_err() {`},
		{"a file", `if err:=os.WriteFile("a",[]byte("b"),0644);err!=nil{fmt.Println(err)}`, `if let Err(err) = write_file("a", b"b", 0o644) {`},
		{"a file from a variable", dir + `err:=os.WriteFile(dir,[]byte(os.Getenv("B")),0600);if err!=nil{fmt.Println("none")}`, `if write_file(&dir, env::var_os("B").unwrap_or_default().as_encoded_bytes(), 0o600).is_err() {`},
		{"a file from text", `for _,s:=range []string{"a"}{os.WriteFile("a",[]byte(s),0600)};fmt.Println()`, `let _ = write_file("a", s.as_bytes(), 0o600);`},
		{"a zero byte", `os.WriteFile("a\x00",[]byte("a"),0600);fmt.Println()`, `write_file("a\u{0}", b"a", 0o600)`},
		{"a mode with a name", `const mode=0600;os.WriteFile("a",[]byte("b"),mode);fmt.Println()`, `write_file("a", b"b", MODE as u32)`},

		{"why nothing is there", `if _,err:=os.Lstat("a");err!=nil{fmt.Println(err)}`, ""},
		{"what is there", `found,err:=os.Lstat("a");if err!=nil{return};fmt.Println(found.Size())`, ""},
		{"a mode that isn't a permission", `os.MkdirAll("a",os.ModeSticky|0755);fmt.Println()`, ""},
		{"a mode that isn't fixed", `mode:=os.ModePerm;os.MkdirAll("a",mode);fmt.Println()`, ""},
		{"bytes of its own", `text:=[]byte("a");os.WriteFile("a",text,0600);fmt.Println(len(text))`, ""},
		{"an error kept", `err:=os.MkdirAll("a",0700);fmt.Println(err)`, ""},
		{"a permission printed", `fmt.Println(os.ModePerm)`, ""},
	} {
		t.Run(test.name, func(t *testing.T) { writes(t, "func main(){"+test.code+"}", test.want) })
	}
}

func TestFoldersAreMadeFromAnyPath(t *testing.T) {
	for _, path := range []string{`"a"`, `os.Args[1]`, `filepath.Dir(os.Getenv("A"))`} {
		out := Emit(checked(t, `package main;import("fmt";"os";"path/filepath");func main(){fmt.Println(filepath.Dir("a"));if err:=os.MkdirAll(`+path+`,0755);err!=nil{fmt.Println(err)}}`))
		if len(out.Refusals) > 0 {
			t.Fatal(path, out.Refusals)
		}
		if text := rendered(out); !strings.Contains(text, "fn create_folders(path: impl AsRef<std::ffi::OsStr>,") {
			t.Errorf("%s: another form in %s", path, text)
		}
	}
}

func writes(t *testing.T, code, want string) {
	t.Helper()
	var imports string
	for _, path := range []string{"bufio", "errors", "fmt", "os", "path/filepath", "strconv", "strings"} {
		if strings.Contains(code, path[strings.LastIndex(path, "/")+1:]+".") {
			imports += "import " + `"` + path + `";`
		}
	}
	out := Emit(checked(t, "package main;"+imports+code))
	if want == "" {
		if len(out.Refusals) == 0 {
			t.Fatalf("it isn't refused:\n%s", out.Files[0].Rust)
		}
		return
	}
	if len(out.Refusals) > 0 {
		t.Fatal(out.Refusals)
	}
	if text := onOneLine(out.Files[0].Rust); !strings.Contains(text, want) {
		t.Errorf("%s isn't in\n%s", want, text)
	}
}

func TestOneFolderIsImported(t *testing.T) {
	out := Emit(checked(t, `package main;import "os";func main(){os.Mkdir("a",0755)}`))
	if text := rendered(out); !strings.Contains(text, "use helpers::create_folder;") && !strings.Contains(text, "use helpers::{create_folder};") {
		t.Error(out.Refusals, text)
	}
}
