package plain

import (
	"strings"
	"testing"
)

func TestAskingAboutAFile(t *testing.T) {
	const info = `info,err:=os.Stat(os.Args[1]);if err!=nil{return};`
	const file = `file,err:=os.Open(os.Args[1]);if err!=nil{return};defer file.Close();`
	for _, test := range []struct{ name, code, want string }{
		{"there", `if _,err:=os.Stat(os.Args[1]);err==nil{fmt.Println("yes")}`, `if fs::metadata(&env::args_os().nth(1).unwrap()).is_ok() {`},
		{"not there", `if _,err:=os.Stat("a");err!=nil{fmt.Println("no")}`, `if fs::metadata("a").is_err() {`},
		{"there, in two steps", `_,err:=os.Stat("a");if err==nil{fmt.Println("yes")}`, `if fs::metadata("a").is_ok() {`},
		{"a link there", `if _,err:=os.Lstat("a");err==nil{fmt.Println("yes")}`, `if lstat("a").is_ok() {`},
		{"made without trouble", `if err:=os.MkdirAll("a",0755);err==nil{fmt.Println("yes")}`, `if create_folders("a", 0o755).is_ok() {`},
		{"its size", info + `fmt.Println(info.Size())`, `info.len() as i64`},
		{"a folder", info + `if info.IsDir(){fmt.Println("folder")}`, `if info.is_dir() {`},
		{"what it is", info + `fmt.Println(info.IsDir())`, `let Ok(info) = fs::metadata(&env::args_os().nth(1).unwrap()) else {`},
		{"an open file", file + `info,failed:=file.Stat();if failed!=nil{return};fmt.Println(info.Size())`, `let Ok(info) = file.metadata() else {`},
		{"missing", `if _,err:=os.Stat("a");os.IsNotExist(err){fmt.Println("no")}`, `if fs::metadata("a").is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {`},
		{"not missing, in two steps", `_,err:=os.Stat("a/b");if !os.IsNotExist(err){fmt.Println("yes")}`, `if !fs::metadata("a/b").is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {`},
		{"no answer because it's missing", `if _,err:=os.Stat("a");err!=nil{if os.IsNotExist(err){fmt.Println("no")}}`, `if let Err(err) = fs::metadata("a") { if err.kind() == io::ErrorKind::NotFound {`},

		{"missing, by a name from outside", `if _,err:=os.Stat(os.Args[1]);os.IsNotExist(err){fmt.Println("no")}`, ""},
		{"missing on another computer", `if _,err:=os.Stat("\\\\a\\b");os.IsNotExist(err){fmt.Println("no")}`, ""},
		{"missing from the top", `if _,err:=os.Stat("/a");os.IsNotExist(err){fmt.Println("no")}`, ""},
		{"missing on a drive", `if _,err:=os.Stat("q:a");os.IsNotExist(err){fmt.Println("no")}`, ""},
		{"missing and why", `if _,err:=os.Stat("a");os.IsNotExist(err){fmt.Println(err)}`, ""},
		{"no answer, why and whether it's missing", `if _,err:=os.Stat("a");err!=nil{if os.IsNotExist(err){fmt.Println(err)}}`, ""},
		{"missing when it's removed", `if err:=os.Remove("a");err!=nil{if os.IsNotExist(err){fmt.Println("no")}}`, ""},
		{"missing or something else", `if _,err:=os.Stat("a");os.IsNotExist(err){fmt.Println("no")}else if err!=nil{fmt.Println("why")}`, ""},
		{"missing, asked twice", `if _,err:=os.Stat("a");os.IsNotExist(err){fmt.Println(os.IsNotExist(err))}`, ""},
		{"missing, and told something about it", `info,err:=os.Stat("a");if os.IsNotExist(err){return};fmt.Println(info.Size())`, ""},
		{"information or whether it's missing", `info,err:=os.Stat("a");if err!=nil{if os.IsNotExist(err){fmt.Println("no")};return};fmt.Println(info.Size())`, ""},
		{"whether it's missing, kept", `_,err:=os.Stat("a");gone:=os.IsNotExist(err);fmt.Println(gone)`, ""},
		{"why it isn't there", `if _,err:=os.Stat("a");err!=nil{fmt.Println(err)}`, ""},
		{"no reason when it's there", `if _,err:=os.Stat("a");err==nil{fmt.Println(err)}`, ""},
		{"why there's no information", `info,err:=os.Stat("a");if err!=nil{fmt.Println(err);return};fmt.Println(info.Size())`, ""},
		{"information before the check", `info,err:=os.Stat("a");fmt.Println(info.Size());if err!=nil{return}`, ""},
		{"its name", info + `fmt.Println(info.Name())`, ""},
		{"its mode", info + `fmt.Println(info.Mode())`, ""},
		{"information passed on", `show:=func(i os.FileInfo){fmt.Println(i.Size())};` + info + `show(info)`, ""},
		{"standard input", `info,err:=os.Stdin.Stat();if err!=nil{return};fmt.Println(info.Size())`, ""},
	} {
		t.Run(test.name, func(t *testing.T) { writes(t, "func main(){"+test.code+"}", test.want) })
	}
}

func TestWhyAFileIsUnknownIsRefusedByName(t *testing.T) {
	out := Emit(checked(t, `package main;import("fmt";"os");func main(){if _,err:=os.Stat("a");err!=nil{fmt.Println(err)}}`))
	if len(out.Refusals) == 0 || !strings.Contains(out.Refusals[0].Reason, "the reason why a file can't be looked up") {
		t.Error(out.Refusals)
	}
}
