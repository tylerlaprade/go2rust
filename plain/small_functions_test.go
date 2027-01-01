package plain

import "testing"

func TestSmallFunctions(t *testing.T) {
	const use = `;func main(){show("a","b",2)}`
	for _, test := range []struct{ name, code, want string }{
		{"a number tested in a header", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,64);err==nil{fmt.Println(size,p,n)}}` + use, `if let Ok(size) = s.parse::<i64>() {`},
		{"a number tested in a header with more", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,64);err==nil&&size>5{fmt.Println(size,p,n)}}` + use, `if let Ok(size) = s.parse::<i64>() && size > 5 {`},
		{"a number tested in a header with a choice", `func show(s,p string,n int){if size,err:=strconv.Atoi(s);err==nil&&(size>5||n>1){fmt.Println(size,p,n)}}` + use, `if let Ok(size) = s.parse::<isize>() && (size > 5 || n > 1) {`},
		{"a number tested in a header with two more", `func show(s,p string,n int){if size,err:=strconv.Atoi(s);err==nil&&size>5&&n>1{fmt.Println(size,p,n)}}` + use, `if let Ok(size) = s.parse::<isize>() && size > 5 && n > 1 {`},
		{"a number tested in a header with a call that prints", `func big(n int64)bool{fmt.Println("asked",n);return n>5};func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,64);err==nil&&big(size){fmt.Println(size,p,n)}else{fmt.Println("no")}}` + use, `if let Ok(size) = s.parse::<i64>() && big(size) {`},
		{"a number tested with more beside one nobody reads", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,64);err==nil&&size>5{fmt.Println(size,p,n)};if _,err:=strconv.ParseInt(p,10,64);err!=nil{fmt.Println("no")}}` + use, `if let Ok(size) = s.parse::<i64>() && size > 5 {`},
		{"a number tested with more beside a function's error", `func half(s string)(int,error){n,err:=strconv.Atoi(s);if err!=nil{return 0,err};return n/2,nil};func show(s,p string,n int){if size,err:=strconv.Atoi(s);err==nil&&size>5{fmt.Println(size,p,n)};h,err:=half(p);if err!=nil{fmt.Println(err);return};fmt.Println(h)}` + use, `if let Ok(size) = s.parse::<isize>() && size > 5 {`},
		{"a number tested first", `func show(s,p string,n int){size,err:=strconv.ParseInt(s,10,64);if err!=nil{fmt.Println("no");return};fmt.Println(size,p,n)}` + use, `let Ok(size) = s.parse::<i64>() else {`},
		{"a small number", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,8);err==nil{fmt.Println(size,p,n)}}` + use, `s.parse::<i8>().map(i64::from)`},
		{"a number as wide as int", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,0);err==nil{fmt.Println(size,p,n)}}` + use, `s.parse::<isize>().map(|n| n as i64)`},
		{"a number nobody reads", `func show(s,p string,n int){if _,err:=strconv.ParseInt(s,10,64);err!=nil{fmt.Println("no",p,n)}}` + use, `if s.parse::<i64>().is_err() {`},
		{"repeated", `func show(s,p string,n int){fmt.Println(strings.Repeat(s,3),p,n)}` + use, `s.repeat(3)`},
		{"repeated as often as asked", `func show(s,p string,n int){fmt.Println(strings.Repeat(s,n),p)}` + use, `s.repeat(usize::try_from(n).unwrap())`},
		{"fixed text repeated", `func show(s,p string,n int){line:=strings.Repeat("-",10);fmt.Println(line,s,p,n)}` + use, `let line = "-".repeat(10);`},
		{"every match replaced", `func show(s,p string,n int){fmt.Println(strings.ReplaceAll(s,p,"c"),n)}` + use, `s.replace(p, "c")`},
		{"replaced without end", `func show(s,p string,n int){fmt.Println(strings.Replace(s,p,"c",-1),n)}` + use, `s.replace(p, "c")`},
		{"two matches replaced", `func show(s,p string,n int){fmt.Println(strings.Replace(s,p,"c",2),n)}` + use, `s.replacen(p, "c", 2)`},
		{"replaced in itself", `func show(s,p string,n int){for range n{s=strings.ReplaceAll(s,p,s)};fmt.Println(s)}` + use, `s = s.replace(p, &s);`},
		{"a start cut off", `func show(s,p string,n int){fmt.Println(strings.TrimPrefix(s,p),n)}` + use, `s.strip_prefix(p).unwrap_or(s)`},
		{"an end cut off", `func show(s,p string,n int){fmt.Println(strings.TrimSuffix(s,".txt"),p,n)}` + use, `s.strip_suffix(".txt").unwrap_or(s)`},
		{"a start cut off and kept", `func show(s,p string,n int){s+=p;s=strings.TrimPrefix(s,p);fmt.Println(s,n)}` + use, `s = s.strip_prefix(p).unwrap_or(&s).to_string();`},
		{"a field's start cut off", `type row struct{name string};func (r row) show(){if n,err:=strconv.Atoi(strings.TrimPrefix(r.name,"row"));err==nil{fmt.Println(n)}};func main(){row{"row1"}.show()}`, `self.name.strip_prefix("row").unwrap_or(&self.name).parse::<isize>()`},
		{"made small", `func main(){for _,s:=range []string{"Ab","C"}{fmt.Println(strings.ToLower(s))}}`, `.to_ascii_lowercase()`},

		{"a number in another base", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,16,64);err==nil{fmt.Println(size,p,n)}}` + use, ""},
		{"a number in any base", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,0,64);err==nil{fmt.Println(size,p,n)}}` + use, ""},
		{"a number in a base that changes", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,n,64);err==nil{fmt.Println(size,p)}}` + use, ""},
		{"a number of ten bits", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,10);err==nil{fmt.Println(size,p,n)}}` + use, ""},
		{"a number with its error dropped", `func show(s,p string,n int){size,_:=strconv.ParseInt(s,10,64);fmt.Println(size,p,n)}` + use, ""},
		{"a number with its error shown", `func show(s,p string,n int){size,err:=strconv.ParseInt(s,10,64);if err!=nil{fmt.Println(err);return};fmt.Println(size,p,n)}` + use, ""},
		{"a number returned with its error", `func read(s string)(int64,error){return strconv.ParseInt(s,10,64)};func main(){n,err:=read("1");if err!=nil{return};fmt.Println(n)}`, ""},
		{"a number read after its error", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,64);err==nil{fmt.Println(size)}else{fmt.Println(size,p,n)}}` + use, ""},
		{"a number whose test has another way in", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,64);err==nil&&size>5||n>1{fmt.Println(size,p)}}` + use, ""},
		{"a number whose error is read after more tests", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,64);err==nil&&size>5{fmt.Println(size,p,n)}else{fmt.Println(err)}}` + use, ""},
		{"a number whose error is tested after more tests", `func show(s,p string,n int){if size,err:=strconv.ParseInt(s,10,64);err==nil&&size>5{fmt.Println(size,p,n)}else if err!=nil{fmt.Println("no")}}` + use, ""},
		{"a number without a sign", `func show(s,p string,n int){if size,err:=strconv.ParseUint(s,10,64);err==nil{fmt.Println(size,p,n)}}` + use, ""},
		{"repeated less than never", `func show(s,p string,n int){fmt.Println(strings.Repeat(s,-1),p,n)}` + use, ""},
		{"replaced as often as asked", `func show(s,p string,n int){fmt.Println(strings.Replace(s,p,"c",n))}` + use, ""},
		{"a start cut off a call", `func name()string{fmt.Println("asked");return "ab"};func main(){fmt.Println(strings.TrimPrefix(name(),"a"))}`, ""},
		{"a start cut off a sum", `func show(s,p string,n int){fmt.Println(strings.TrimPrefix(s+p,"a"),n)}` + use, ""},
		{"cut with both texts from one call", `func pair()(string,string){return "ab","a"};func main(){fmt.Println(strings.TrimPrefix(pair()))}`, ""},
		{"cut from a record that the same sum changes", `type box struct{name string};func (b *box) rename()string{b.name="b";return "c"};func main(){b:=&box{"ab"};fmt.Println(strings.TrimPrefix(b.name,"a")+b.rename())}`, ""},
		{"text outside ASCII made small", `func main(){for _,s:=range []string{"Ab","\u0130"}{fmt.Println(strings.ToLower(s))}}`, ""},
		{"any text made small", `func main(){fmt.Println(strings.ToLower(fmt.Sprint(1)))}`, ""},
		{"a file's line replaced", `func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(strings.ReplaceAll(lines.Text(),"a","b"))}}`, ""},
		{"a file's line cut", `func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){fmt.Println(strings.TrimPrefix(lines.Text(),"a"))}}`, ""},
		{"a file's line as a number", `func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){if n,err:=strconv.ParseInt(lines.Text(),10,64);err==nil{fmt.Println(n)}}}`, ""},
	} {
		t.Run(test.name, func(t *testing.T) { writes(t, test.code, test.want) })
	}
}
