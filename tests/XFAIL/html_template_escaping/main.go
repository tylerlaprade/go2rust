package main

import (
	"html/template"
	"os"
)

type Item struct {
	Name  string
	Price float64
	URL   string
}

func main() {
	t := template.Must(template.New("p").Parse(`<ul>{{range .}}<li><a href="{{.URL}}">{{.Name}}</a> ${{printf "%.2f" .Price}}</li>{{end}}</ul>
<script>var items = {{.}};</script>
`))
	t.Execute(os.Stdout, []Item{{"<Tea & Co>", 3.5, "http://x.org/?q=a b"}, {"Cake", 2, "javascript:alert(1)"}})
}
