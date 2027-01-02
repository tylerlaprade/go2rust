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
		{"a name that varies", `func main(){for _,name:=range []string{"A","B"}{fmt.Println(os.Getenv(name))}}`, `env::var_os(name).unwrap_or_default()`},
		{"a function that returns it", `func at()string{return os.Getenv("AT")};func main(){fmt.Println(at())}`, `fn at() -> OsString {`},
		{"a copy", `func main(){` + at + `to:=at;fmt.Println(at,to)}`, `let to = at.clone();`},
		{"a path", `func main(){fmt.Println();os.Remove(os.Getenv("AT"))}`, `remove(env::var_os("AT").unwrap_or_default())`},
		{"its folder", `func main(){` + at + `fmt.Println(filepath.Dir(at))}`, `folder_of(&at)`},
		{"a folder returned", `func home()string{return filepath.Dir(os.Getenv("AT"))};func main(){fmt.Println(home())}`, `fn home() -> PathBuf {`},

		{"a name with an equals sign", `func main(){fmt.Println(os.Getenv("A=B"))}`, `env::var_os("A=B").unwrap_or_default()`},
		{"no name", `func main(){fmt.Println(os.Getenv(""))}`, `env::var_os("").unwrap_or_default()`},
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
		{"one folder", dir + `if err:=os.Mkdir(dir,0755);err!=nil{fmt.Println("none")}`, `if create_folder(&dir, 0o755, false).is_err() {`},
		{"one folder and why not", dir + `if err:=os.Mkdir(dir,0755);err!=nil{fmt.Println(err)}`, `if let Err(err) = create_folder(&dir, 0o755, false) {`},
		{"one folder nobody checks", `os.Mkdir("a",os.ModePerm);fmt.Println()`, `fs::create_dir("a");`},
		{"one folder from a call and why not", `if err:=os.Mkdir(filepath.Dir(os.Getenv("AT")),0755);err!=nil{fmt.Println(err)}`, `if let Err(err) = create_folder(`},
		{"one folder with a mode that isn't a permission", `os.Mkdir("a",os.ModeSticky|0755);fmt.Println()`, ""},
		{"something there", dir + `if _,err:=os.Lstat(dir);err!=nil{fmt.Println("none")}`, `if fs::symlink_metadata(&dir).is_err() {`},
		{"a fixed name there", `if _,err:=os.Lstat("a");err!=nil{fmt.Println("none")}`, `if fs::symlink_metadata("a").is_err() {`},
		{"folders", dir + `if err:=os.MkdirAll(dir,0755);err!=nil{fmt.Println("none")}`, `if create_folder(&dir, 0o755, true).is_err() {`},
		{"folders and why not", dir + `if err:=os.MkdirAll(dir,0755);err!=nil{fmt.Println(err)}`, `if let Err(err) = create_folder(&dir, 0o755, true) {`},
		{"folders nobody checks", `os.MkdirAll("a/b",os.ModePerm);fmt.Println()`, `fs::create_dir_all("a/b");`},
		{"a possibly empty folder", `if err:=os.MkdirAll(os.Getenv("DIR"),0777);err!=nil{fmt.Println(err)}`, `create_folder(env::var_os("DIR").unwrap_or_default(), 0o777, true)`},
		{"folders from an argument", `if err:=os.MkdirAll(os.Args[1],0755);err!=nil{fmt.Println("none")}`, `if create_folder(&env::args_os().nth(1).unwrap(), 0o755, true).is_err() {`},
		{"a file with default permissions", `if err:=os.WriteFile("a",[]byte("b"),0666);err!=nil{fmt.Println(err)}`, `if let Err(err) = fs::write("a", b"b") {`},
		{"a failed unchecked write", `os.WriteFile("a",[]byte("b"),0666);fmt.Println()`, `fs::write("a", b"b").unwrap();`},
		{"an executable", `if err:=os.WriteFile("a",[]byte("b"),0755);err!=nil{fmt.Println(err)}`, `write_file("a", b"b", 0o755)`},
		{"a private directory tree", `if err:=os.MkdirAll("a/b",0700);err!=nil{fmt.Println(err)}`, `create_folder("a/b", 0o700, true)`},
		{"a file", `if err:=os.WriteFile("a",[]byte("b"),0644);err!=nil{fmt.Println(err)}`, `if let Err(err) = write_file("a", b"b", 0o644) {`},
		{"a file from a variable", dir + `err:=os.WriteFile(dir,[]byte(os.Getenv("B")),0600);if err!=nil{fmt.Println("none")}`, `if write_file(&dir, env::var_os("B").unwrap_or_default().as_encoded_bytes(), 0o600).is_err() {`},
		{"a file from text", `for _,s:=range []string{"a"}{os.WriteFile("a",[]byte(s),0600)};fmt.Println()`, `write_file("a", s.as_bytes(), 0o600).unwrap();`},
		{"a zero byte", `os.WriteFile("a\x00",[]byte("a"),0600);fmt.Println()`, `write_file("a\u{0}", b"a", 0o600)`},
		{"a mode with a name", `const mode=0600;os.WriteFile("a",[]byte("b"),mode);fmt.Println()`, `write_file("a", b"b", MODE as u32)`},

		{"why nothing is there", `if _,err:=os.Lstat("a");err!=nil{fmt.Println(err)}`, `if let Err(err) = fs::symlink_metadata("a") {`},
		{"what is there", `found,err:=os.Lstat("a");if err!=nil{return};fmt.Println(found.Size())`, `found.len() as i64`},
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
		if text := rendered(out); !strings.Contains(text, "fn create_folder(path: impl AsRef<std::path::Path>,") {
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

func TestNativeFileModesAndFailures(t *testing.T) {
	runRust(t, `mod files {`+createFolder+writeFile+`}
fn main() {
    use files::{create_folder, write_file};
    assert!(create_folder("", 0o777, true).is_err());
    create_folder("private/data", 0o700, true).unwrap();
    assert!(create_folder("private", 0o700, false).is_err());
    write_file("private/data/file", b"first", 0o600).unwrap();
    write_file("private/data/file", b"x", 0o666).unwrap();
    assert_eq!(std::fs::read("private/data/file").unwrap(), b"x");
    assert!(write_file("private", b"bad", 0o600).is_err());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for path in ["private", "private/data", "private/data/file"] {
            assert_eq!(std::fs::metadata(path).unwrap().permissions().mode() & 0o077, 0);
        }
        #[cfg(target_os = "linux")]
        if std::path::Path::new("/dev/full").exists() {
            assert!(write_file("/dev/full", b"x", 0o600).is_err());
        }
    }
}`)
}
