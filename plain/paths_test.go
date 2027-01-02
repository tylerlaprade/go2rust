package plain

import (
	"go/importer"
	"go/types"
	"slices"
	"strings"
	"testing"
)

func TestPaths(t *testing.T) {
	const home = `func home()string{program,err:=os.Executable();if err!=nil{panic(err)};return filepath.Dir(program)};`
	const main = "func main(){"
	for _, test := range []struct{ name, code, want string }{
		{"the executable", home + main + `fmt.Println(home())}`, "env::current_exe()"},
		{"a folder", home + main + `fmt.Println(home())}`, "fn home() -> PathBuf {"},
		{"a fixed name", home + main + `fmt.Println(filepath.Join(home(),"a.txt"))}`, `home().join("a.txt")`},
		{"two names", home + main + `fmt.Println(filepath.Join(home(),"a","..b"))}`, `home().join("a").join("..b")`},
		{"a file", home + main + `fmt.Println();os.Remove(filepath.Join(home(),"a"))}`, `remove(home().join("a"))`},
		{"a file read", home + main + `data,err:=os.ReadFile(filepath.Join(home(),"a"));if err!=nil{return};fmt.Println(len(data))}`, `fs::read(home().join("a"))`},
		{"a name kept", home + main + `path:=home();fmt.Println(path);os.Remove(path)}`, "remove(&path)"},
		{"a path copied", home + main + `path:=home();same:=path;fmt.Println(path,same)}`, "let same = path.clone();"},
		{"the program's own type", home + "type PathBuf struct{n int};" + main + `fmt.Println(home(),PathBuf{1}.n)}`, "fn home() -> std::path::PathBuf {"},
		{"a path used to create a file", home + main + `file,err:=os.Create(filepath.Join(home(),"a"));if err!=nil{return};defer file.Close();if _,err:=file.WriteString("a");err!=nil{fmt.Println(err)}}`, `fs::File::create(home().join("a"))`},

		{"a path beside an error", home + main + `path:=home();if err:=os.Remove(path);err!=nil{fmt.Fprintf(os.Stderr,"no %s: %v\n",home(),err)}}`, `io::stderr().write_all(&[b"no ", home().as_os_str().as_encoded_bytes(), format!(": {err}\n").as_bytes()].concat()).unwrap();`},
		{"a path that must come first", home + main + `n:=1;func(){n=2}();fmt.Println(n,home())}`, `result.as_os_str().as_encoded_bytes()`},
		{"text that must come first", "func next()int{fmt.Println();return 1};" + main + `fmt.Fprintln(os.Stderr,"a",next());fmt.Println(filepath.Dir("a"))}`, `eprintln!("a {}", next());`},

		{"a name with a separator", home + main + `fmt.Println(filepath.Join(home(),"a/b"))}`, ""},
		{"a name with a volume", home + main + `fmt.Println(filepath.Join(home(),"c:"))}`, ""},
		{"the folder above", home + main + `fmt.Println(filepath.Join(home(),".."))}`, ""},
		{"an empty name", home + main + `fmt.Println(filepath.Join(home(),""))}`, ""},
		{"a name that isn't fixed", home + main + `for _,name:=range []string{"a"}{fmt.Println(filepath.Join(home(),name))}}`, ""},
		{"a name after the program", main + `program,err:=os.Executable();if err!=nil{return};fmt.Println(filepath.Join(program,"a"))}`, ""},
		{"a path of its own joined to text", home + main + `fmt.Println(filepath.Join("a",home()))}`, ""},
		{"a list joined", main + `names:=[]string{"a","b"};fmt.Println(filepath.Join(names...))}`, ""},
		{"an argument joined", main + `fmt.Println(filepath.Join(os.Args[1],"a"))}`, ""},
		{"a folder of text", main + `fmt.Println(filepath.Dir("a/b"))}`, `folder("a/b")`},
		{"text joined", main + `for _,name:=range []string{"a"}{fmt.Println(filepath.Join(name,"b","../c"))}}`, `join(&[name, "b", "../c"])`},
		{"a joined parameter", `func beside(path string)string{return filepath.Join(filepath.Dir(path),"b")};` + main + `fmt.Println(beside("a"))}`, `join(&[&folder(path), "b"])`},
		{"a sum", home + main + `fmt.Println(home()+"a")}`, ""},
		{"a comparison", home + main + `fmt.Println(home()=="a")}`, ""},
		{"a length", home + main + `fmt.Println(len(home()))}`, ""},
		{"a formatted text", home + main + `s:=fmt.Sprintf("%s",home());fmt.Println(s)}`, ""},
		{"a text parameter", home + `func show(s string){fmt.Println(s)};` + main + `show(home())}`, ""},
		{"a path or text", `func home(b bool)string{program,err:=os.Executable();if err!=nil{return ""};return program};` + main + `fmt.Println(home(true))}`, ""},
		{"a new value", home + main + `path:=home();path="a";fmt.Println(path)}`, ""},
		{"a field", home + "type place struct{path string};" + main + `p:=place{home()};fmt.Println(p.path)}`, ""},
		{"a width", home + main + `fmt.Printf("%900s",home())}`, ""},
		{"a function value", home + main + `find:=home;fmt.Println(find())}`, ""},
		{"no check", main + `program,_:=os.Executable();fmt.Println(program)}`, ""},
	} {
		t.Run(test.name, func(t *testing.T) {
			imports := `import("fmt";"os";"path/filepath");`
			if !strings.Contains(test.code, "filepath.") {
				imports = `import("fmt";"os");`
			}
			if !strings.Contains(test.code, "os.") {
				imports = `import("fmt";"path/filepath");`
			}
			out := Emit(checked(t, "package main;"+imports+test.code))
			if test.want == "" {
				if len(out.Refusals) == 0 {
					t.Fatalf("it isn't refused:\n%s", out.Files[0].Rust)
				}
				return
			}
			if len(out.Refusals) > 0 {
				t.Fatal(out.Refusals)
			}
			if text := out.Files[0].Rust; !strings.Contains(text, test.want) {
				t.Errorf("%s isn't in\n%s", test.want, text)
			}
		})
	}
}

func TestPathsFromAnotherPackageAreListedInOrder(t *testing.T) {
	own := checked(t, `package place;import("os";"path/filepath");func Home()string{program,err:=os.Executable();if err!=nil{panic(err)};return filepath.Dir(program)}`)
	program := checkedWith(t, types.Config{Importer: withPackage{importer.Default(), own.Types}}, `package main;import("fmt";"place");func main(){
`+strings.Repeat("fmt.Println(place.Home())\n", 12)+"}")
	var lines []int
	for _, why := range Emit(own, program).Refusals {
		lines = append(lines, why.Position.Line)
	}
	if len(lines) != 12 || !slices.IsSorted(lines) {
		t.Errorf("the lines are %v", lines)
	}
}

func TestNativePathCleaning(t *testing.T) {
	source := `mod paths {` + tidyPath + folderOf + textFolder + textJoin + `}
fn main() {
    use paths::{folder, join};
    use std::path::{Path, MAIN_SEPARATOR_STR};
    for (parts, want) in [
        (vec![".", "note"], "note"),
        (vec!["saves", "/note"], "saves/note"),
        (vec!["one", "..", "..", "two"], "../two"),
        (vec!["..", "..", "file"], "../../file"),
        (vec!["a", ".."], "."),
        (vec!["", ""], ""),
        (vec!["/", "..", "file"], "/file"),
    ] {
        assert_eq!(join(&parts), want.replace('/', MAIN_SEPARATOR_STR));
    }
    for (name, want) in [("a", "."), ("", "."), ("a/", "a"), ("a/.", "a"), ("a/b/../prog", "a"), ("/", "/")] {
        assert_eq!(folder(name), want.replace('/', MAIN_SEPARATOR_STR));
    }
    assert_eq!(paths::folder_of(Path::new("link/../prog")), Path::new("."));
    #[cfg(windows)]
    {
        assert_eq!(folder("C:rel"), "C:.");
        assert_eq!(join(&["base", "D:/child"]), r"base\D:\child");
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let name = std::ffi::OsStr::from_bytes(b"\xff/file");
        assert_eq!(paths::folder_of(name).as_os_str().as_bytes(), b"\xff");
    }
}`
	runRust(t, source)
}
