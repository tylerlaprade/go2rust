package plain

import (
	"strings"
	"testing"
)

const splitter = `package main
import ("fmt";"os";"strings")
func name() string { return fmt.Sprintf("%d,%d", len(os.Args), 2) }
func show(list []string) { fmt.Println(len(list)) }
func main() { s := name() + "a,b"; fmt.Println(s); `

func TestSplitAndJoin(t *testing.T) {
	for code, want := range map[string]string{
		`for _, w := range strings.Split(s, ",") { fmt.Println(w) }`:                      `for w in s.split(",") { println!("{w}"); }`,
		`for i, w := range strings.Split(s, ",") { fmt.Println(i, w) }`:                   `in (0isize..).zip(s.split(",")) {`,
		`for range strings.Split(s, ",") { fmt.Println("x") }`:                            `for _ in 0..s.split(",").count() {`,
		`for _, w := range strings.Split(s, "") { fmt.Println(w) }`:                       `for w in s.chars().map(String::from) {`,
		`for _, w := range strings.Split(s, ",") { w += "!"; fmt.Println(w) }`:            `for w in s.split(",") { let mut w = w.to_string();`,
		`for _, w := range strings.Split(s, ",") { s = w; fmt.Println(s) }`:               `for w in s.clone().split(",") { s = w.to_string();`,
		`for _, w := range strings.Split(name(), ",") { fmt.Println(w) }`:                 `for w in name().split(",") {`,
		`parts := strings.Split(s, ","); fmt.Println(parts[0], len(parts))`:               `let parts = s.split(",").map(String::from).collect::<Vec<_>>();`,
		`parts := strings.Split(s, ""); fmt.Println(parts[0])`:                            `let parts = s.chars().map(String::from).collect::<Vec<_>>();`,
		`parts := strings.Split(s, ","); parts[0] = "z"; fmt.Println(parts[0])`:           `parts[0] = "z".to_string();`,
		`show(strings.Split(s, ","))`:                                                     `show(&s.split(",").map(String::from).collect::<Vec<_>>());`,
		`fmt.Println(len(strings.Split(s, ",")))`:                                         `println!("{}", s.split(",").count() as isize);`,
		`if len(strings.Split(s, ",")) > 2 { fmt.Println("many") }`:                       `if s.split(",").count() > 2 {`,
		`fmt.Println(strings.Split(s, ",")[0])`:                                           `s.split(",").map(String::from).collect::<Vec<_>>()[0]`,
		`l := []string{s, "b"}; fmt.Println(strings.Join(l, "-"))`:                        `println!("{}", l.join("-"));`,
		`l := []string{s, "b", "c"}; n := len(s); fmt.Println(strings.Join(l[1:], s), n)`: `l[1..].join(&s)`,
		`fmt.Println(strings.Join(strings.Split(s, ","), ";"))`:                           `s.split(",").map(String::from).collect::<Vec<_>>().join(";")`,
		`t := strings.Join([]string{s, "b"}, ""); fmt.Println(t)`:                         `let t = [ s.clone(), "b".to_string(), ].join("");`,
		`fmt.Println(strings.Join([]string{}, s))`:                                        `println!("{}", Vec::<String>::new().join(&s));`,
	} {
		out := Emit(checked(t, splitter+code+" }"))
		if len(out.Refusals) > 0 {
			t.Errorf("%s: %v", code, out.Refusals)
		} else if text := onOneLine(rendered(out)); !strings.Contains(text, want) {
			t.Errorf("%s: missing %s: %s", code, want, text)
		}
	}
}

func TestSplitAndJoinRefusals(t *testing.T) {
	for code, why := range map[string]string{
		`for _, w := range strings.Split(s, name()) { fmt.Println(w) }`:                                                                   "the separator could be empty",
		`data, err := os.ReadFile("a"); if err != nil { return }; for _, w := range strings.Split(string(data), "\n") { fmt.Println(w) }`: "file bytes may not be valid UTF-8 here",
		`l := []string{s, "b"}; fmt.Println(strings.Join(l[:1], s))`:                                                                      "a list or map is passed, copied or kept",
		`fmt.Println(strings.Join(os.Args[1:], " "))`:                                                                                     "",
	} {
		whys := strings.Join(Check(checked(t, splitter+code+" }")), "\n")
		if whys == "" || !strings.Contains(whys, why) {
			t.Errorf("%s: %s", code, whys)
		}
	}
}
