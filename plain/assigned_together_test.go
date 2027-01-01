package plain

import "testing"

func TestVariablesAssignedTogether(t *testing.T) {
	const process = `func process(s string)(string,bool){return s+"b",s==""};`
	const read = `func main(){file,err:=os.Open("a");if err!=nil{return};defer file.Close();lines:=bufio.NewScanner(file);for lines.Scan(){`
	for _, test := range []struct{ name, code, want string }{
		{"from a call", process + `func main(){line:="a";skip:=false;for range 2{line,skip=process(line);fmt.Println(line,skip)}}`, `(line, skip) = process(&line);`},
		{"one of two", process + `func main(){skip:=false;for range 2{_,skip=process("a");fmt.Println(skip)}}`, `(_, skip) = process("a");`},
		{"swapped", `func main(){a,b:=1,2;for range 3{a,b=b,a+b};fmt.Println(a,b)}`, `(a, b) = (b, a + b);`},
		{"into a list", `func two(a,b int)(int,int){return b,a};func main(){l:=[]int{1,2};a:=3;l[0],a=two(l[1],a);fmt.Println(l[0],a)}`, `l[0] = value`},
		{"into a field", `type box struct{n int};func two(a,b int)(int,int){return b,a};func main(){b:=box{1};a:=3;b.n,a=two(b.n,a);fmt.Println(b.n,a)}`, `b.n = value`},
		{"a line after a variable", process + read + `var skip bool;line:=lines.Text();line,skip=process(line);if skip{continue};fmt.Println(line)}}`, `for mut line in scan_lines(&file) {`},
		{"a line after a print", read + `fmt.Println("a");line:=lines.Text();fmt.Println(line)}}`, `for input in scan_lines(&file) {`},
		{"a line after a variable with a value", read + `var n=len(os.Args);line:=lines.Text();fmt.Println(line,n)}}`, `for input in scan_lines(&file) {`},
		{"a line after two variables", read + `var skip,other bool;line:=lines.Text();fmt.Println(line,skip,other)}}`, `for line in scan_lines(&file) {`},
	} {
		t.Run(test.name, func(t *testing.T) { writes(t, test.code, test.want) })
	}
}
