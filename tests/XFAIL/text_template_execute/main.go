package main

import (
	"errors"
	"fmt"
	"os"
	"strings"
	"text/template"
)

type Person struct {
	Name  string
	Age   int
	Tags  []string
	Boss  *Person
	extra string
}

func (p Person) Greeting(prefix string) string { return prefix + ", " + p.Name }
func (p *Person) Initial() string            { return p.Name[:1] }
func (p Person) Check() (string, error) {
	if p.Age < 0 {
		return "", errors.New("negative age")
	}
	return "fine", nil
}

const page = `{{define "tag"}}<{{.}}>{{end -}}
{{.Name}} is {{.Age}}; {{.Greeting "Hi"}}; {{upper .Name}}; {{.Initial}}
{{range $i, $t := .Tags}}{{if $i}}, {{end}}{{template "tag" $t}}{{else}}no tags{{end}}
{{with .Boss}}boss {{.Name}}{{else}}no boss{{end}}
{{if and (gt .Age 30) (lt .Age 40)}}thirties{{else if ge .Age 40}}older{{else}}younger{{end}}
{{len .Tags}} {{index .Tags 0}} {{printf "%05.1f|%q" 3.14159 .Name}} {{.Name | printf "%s!" | upper}}
{{.Check}} {{join .Tags "+"}} {{html "<b>"}} {{js "it's"}} {{urlquery "a b"}}
`

func main() {
	funcs := template.FuncMap{"upper": strings.ToUpper, "join": strings.Join}
	t := template.Must(template.New("page").Funcs(funcs).Parse(page))
	ada := Person{Name: "Ada", Age: 36, Tags: []string{"math", "engines"}, Boss: &Person{Name: "Charles"}}
	if err := t.Execute(os.Stdout, &ada); err != nil {
		fmt.Println("error:", err)
	}
	bob := Person{Name: "Bob", Age: -1}
	if err := t.Execute(os.Stdout, &bob); err != nil {
		fmt.Println("\nerror:", err)
	}
	_, err := template.New("bad").Parse("{{.Name")
	fmt.Println("parse error:", err)
	err = template.Must(template.New("m").Parse("{{.Missing}}")).Execute(os.Stdout, ada)
	fmt.Println("\nexec error:", err)
	m := map[string]int{"b": 2, "a": 1}
	template.Must(template.New("map").Parse("{{range $k, $v := .}}{{$k}}={{$v}} {{end}}\n")).Execute(os.Stdout, m)
}
