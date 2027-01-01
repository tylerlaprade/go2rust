package plain

import "testing"

func TestErrorsOfTheLibraryPassedOn(t *testing.T) {
	const inMain = `;func main(){if err:=f();err!=nil{fmt.Println(err)}}`
	const open = `file,err:=os.Open("a");if err!=nil{return err};defer file.Close();`
	for _, test := range []struct{ name, code, want string }{
		{"opened", `func f()error{` + open + `return nil}` + inMain, `let file = open_file("a")?;`},
		{"opened, beside a value", `func f()(int,error){file,err:=os.Open("a");if err!=nil{return 0,err};defer file.Close();return 1,nil};func main(){n,err:=f();if err!=nil{fmt.Println(err);return};fmt.Println(n)}`, `let file = open_file("a")?;`},
		{"opened, beside text", `func f()(string,error){file,err:=os.Open("a");if err!=nil{return "",err};defer file.Close();return "b",nil};func main(){s,err:=f();if err!=nil{fmt.Println(err);return};fmt.Println(s)}`, `let file = open_file("a")?;`},
		{"created", `func f()error{file,err:=os.Create("a");if err!=nil{return err};defer file.Close();return nil}` + inMain, `let file = create_file("a")?;`},
		{"wrapped", `func f()error{file,err:=os.Open("a");if err!=nil{return fmt.Errorf("f: %w",err)};defer file.Close();return nil}` + inMain, `Err(err) => { return Err(format!("f: {err}").into()); }`},
		{"wrapped as text", `func f()error{if err:=os.Remove("a");err!=nil{return fmt.Errorf("f: %s, %v",err,err)};return nil}` + inMain, `{ return Err(format!("f: {err}, {err}").into()); }`},
		{"printed first", `func f()error{if err:=os.Remove("a");err!=nil{fmt.Println(err);return err};return nil}` + inMain, `{ println!("{err}"); return Err(err.into()); }`},
		{"one folder", `func f()error{if err:=os.Mkdir("a",0755);err!=nil{return err};return nil}` + inMain, `create_folder("a", 0o755).map_err(|error| file_error("mkdir", "a", &error))?;`},
		{"folders, in two steps", `func f()error{err:=os.MkdirAll("a",0755);if err!=nil{return err};return nil}` + inMain, `create_folders("a", 0o755)?;`},
		{"a whole file", `func f()error{if err:=os.WriteFile("a",[]byte("b"),0644);err!=nil{return err};return nil}` + inMain, `write_file("a", b"b", 0o644)?;`},
		{"written to", `func f()error{file,err:=os.Create("a");if err!=nil{return err};defer file.Close();if _,err:=file.WriteString("b");err!=nil{return err};return nil}` + inMain, `file.write_all(b"b").map_err(|error| file_error("write", "a", &error))?;`},
		{"why reading stopped", `func f()error{` + open + `lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(lines.Text())};if err:=lines.Err();err!=nil{return err};return nil}` + inMain, `if let Some(err) = &lines.error { return Err(err.as_str().into()); }`},
		{"why reading stopped, wrapped", `func f()error{` + open + `lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(lines.Text())};if err:=lines.Err();err!=nil{return fmt.Errorf("f: %w",err)};return nil}` + inMain, `if let Some(err) = &lines.error { return Err(format!("f: {err}").into()); }`},
		{"returned at once", `func f()error{return os.Remove("a")}` + inMain, `{ remove("a").map_err(|error| file_error("remove", "a", &error))?; Ok(()) }`},
		{"returned at once, in a branch", `func f()error{if len(os.Args)>1{return os.Mkdir("a",0700)};return nil}` + inMain, `{ create_folder("a", 0o700).map_err(|error| file_error("mkdir", "a", &error))?; return Ok(()); }`},
		{"a whole file, returned at once", `func f()error{return os.WriteFile("a",[]byte("b"),0644)}` + inMain, `{ write_file("a", b"b", 0o644)?; Ok(()) }`},
		{"its own and the library's", `func f()error{if len(os.Args)>1{return errors.New("no")};return os.MkdirAll("a",0700)}` + inMain, `{ return Err("no".into()); } create_folders("a", 0o700)?; Ok(())`},
		{"a comment keeps the check", "func f()error{if err:=os.MkdirAll(\"a\",0755);err!=nil{\n//why\nreturn err};return nil}" + inMain, `if let Err(err) = create_folders("a", 0o755) {`},
		{"with something else to do", `func f()error{if err:=os.MkdirAll("a",0755);err!=nil{return err}else{fmt.Println("made")};return nil}` + inMain, `if let Err(err) = create_folders("a", 0o755) { return Err(err.into()); } else { println!("made"); }`},

		{"in an else if", `func f()error{if len(os.Args)>1{fmt.Println("a")}else if err:=os.MkdirAll("a",0755);err!=nil{return err};return nil}` + inMain, `else if let Err(err) = create_folders("a", 0o755) { return Err(err.into()); }`},

		{"a path from outside", `func f()error{if err:=os.Mkdir(os.Args[1],0755);err!=nil{return err};return nil}` + inMain, ""},
		{"a path from outside, at once", `func f()error{return os.Remove(os.Getenv("A"))}` + inMain, ""},
		{"a path from outside, wrapped", `func f()error{file,err:=os.Open(os.Args[1]);if err!=nil{return fmt.Errorf("f: %w",err)};defer file.Close();return nil}` + inMain, ""},
		{"beside a path from outside", `func f()error{if err:=os.Mkdir(os.Args[1],0755);err!=nil{fmt.Println(err)};if err:=os.Mkdir("a",0755);err!=nil{return err};return nil}` + inMain, ""},
		{"asked if it's missing", `func f()error{return os.Remove("a")};func main(){if err:=f();err!=nil{fmt.Println(os.IsNotExist(err))}}`, ""},
		{"asked what it is", `func f()error{return os.Remove("a")};func main(){if err:=f();err!=nil{fmt.Println(errors.Is(err,os.ErrNotExist))}}`, ""},
		{"asked for its type", `func f()error{return os.Remove("a")};func main(){if err:=f();err!=nil{_,ok:=err.(*os.PathError);fmt.Println(ok)}}`, ""},
		{"compared", `func f()error{return os.Remove("a")};func main(){if err:=f();err==os.ErrNotExist{fmt.Println("no")}}`, ""},
		{"returned without a check", `func f()error{err:=os.Remove("a");return err}` + inMain, ""},
		{"wrapped without a check", `func f()error{err:=os.Remove("a");return fmt.Errorf("f: %w",err)}` + inMain, ""},
		{"returned when there's none", `func f()error{if err:=os.Remove("a");err==nil{return err};return nil}` + inMain, ""},
		{"beside a value, at once", `func f()(int,error){return 1,os.Remove("a")};func main(){n,err:=f();if err!=nil{fmt.Println(err);return};fmt.Println(n)}`, ""},
		{"why there's no information", `func f()error{if _,err:=os.Stat("a");err!=nil{return err};return nil}` + inMain, ""},
		{"returned as anything", `func g()any{if err:=os.Remove("a");err!=nil{return err};return nil};func f()error{fmt.Println(g()==nil);return nil}` + inMain, ""},
		{"tested again", `func f()error{if err:=os.Remove("a");err!=nil{fmt.Println(err!=nil);return err};return nil}` + inMain, ""},
		{"its text", `func f()error{if err:=os.Remove("a");err!=nil{fmt.Println(err.Error());return err};return nil}` + inMain, ""},
		{"how much was written, at once", `func f()(int,error){file,err:=os.Create("a");if err!=nil{return 0,err};defer file.Close();return file.WriteString("b")};func main(){n,err:=f();if err!=nil{fmt.Println(err);return};fmt.Println(n)}`, ""},
		{"why reading stopped, at once", `func f()error{` + open + `lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(lines.Text())};return lines.Err()}` + inMain, ""},
		{"returned first", `func f()(any,error){if err:=os.Remove("a");err!=nil{return err,nil};return 1,nil};func main(){_,err:=f();if err!=nil{fmt.Println(err)}}`, ""},
		{"kept", `var last error;func f()error{if err:=os.Remove("a");err!=nil{last=err;return err};return nil}` + inMain, ""},
	} {
		t.Run(test.name, func(t *testing.T) { writes(t, test.code, test.want) })
	}
}
