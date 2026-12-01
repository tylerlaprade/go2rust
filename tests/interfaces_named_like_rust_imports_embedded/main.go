package main

import "fmt"

type Display interface{ Show() string }

type Viewer interface{ View() string }

type Both interface {
	Display
	Viewer
}

type item struct{ n int }

func (i item) Show() string { return fmt.Sprint("show ", i.n) }
func (i item) View() string { return fmt.Sprint("view ", i.n) }

func main() {
	var b Both = item{1}
	var c Both = item{1}
	fmt.Println(b.Show(), b.View(), b == c, b)
	type Formatter interface{ Format() string }
	var f Formatter = fmtItem{}
	fmt.Println(f.Format(), f)
}

type fmtItem struct{}

func (fmtItem) Format() string { return "formatted" }
