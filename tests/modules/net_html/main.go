package main

import (
	"fmt"
	"os"
	"strings"

	"golang.org/x/net/html"
	"golang.org/x/net/html/atom"
	"golang.org/x/net/html/charset"
)

func main() {
	const page = `<!DOCTYPE html><title>A &amp; B</title><p class=x>one<p>two <b>bold<i>both</b>rest</i><table><tr><td>cell<div>out</table><script>if (a < b) {}</script><a href="/x?a=1&amp;b=2">link</a><!-- note --><img src=i.png>`
	doc, err := html.Parse(strings.NewReader(page))
	if err != nil {
		panic(err)
	}
	fmt.Println(html.Render(os.Stdout, doc))
	for n := range doc.Descendants() {
		if n.Type == html.ElementNode {
			fmt.Print(n.Data, n.Attr, n.DataAtom == atom.A, " ")
		}
	}
	fmt.Println()
	z := html.NewTokenizer(strings.NewReader(page))
	for {
		t := z.Next()
		if t == html.ErrorToken {
			fmt.Println(z.Err())
			break
		}
		fmt.Printf("%v %q\n", t, z.Token())
	}
	parts, err := html.ParseFragment(strings.NewReader("<li>a<li>b"), &html.Node{Type: html.ElementNode, Data: "ul", DataAtom: atom.Ul})
	fmt.Println(len(parts), err, parts[1].FirstChild.Data)
	fmt.Println(html.EscapeString(`<a b="c">&'`), html.UnescapeString("&eacute;&#x4e16;&notin;&nope;"))
	r, err := charset.NewReader(strings.NewReader("<meta charset=windows-1252>caf\xe9"), "text/html")
	if err != nil {
		panic(err)
	}
	b := make([]byte, 100)
	n, _ := r.Read(b)
	fmt.Println(string(b[:n]))
}
