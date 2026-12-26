package main

import (
	"fmt"
	"strings"

	"github.com/PuerkitoBio/goquery"
)

const page = `<html><head><title>Shop</title></head><body>
<ul id="list"><li class="item first" data-id="1">One <b>bold</b></li><li class="item" data-id="2">Two</li><li class="item last">Three</li></ul>
<div><p>first</p><p lang="en-US">second</p><span>third</span><a href="/a">A</a><a href="https://b.example">B</a></div>
<table><tr><th>k<td>v</table><form><input name=x value=1 checked><input name=y type=text></form></body></html>`

func main() {
	d, err := goquery.NewDocumentFromReader(strings.NewReader(page))
	if err != nil {
		panic(err)
	}
	fmt.Println(d.Find("title").Text(), d.Find("li.item").Length())
	d.Find("li").Each(func(i int, s *goquery.Selection) {
		id, ok := s.Attr("data-id")
		h, _ := s.Html()
		fmt.Println(i, id, ok, s.HasClass("first"), h)
	})
	for _, q := range []string{"li:nth-child(2)", "li:not(.item)", "p + p", "p ~ span", "a[href^=https]", "p[lang|=en]", "ul > li:last-child", "li:contains('Tw')", "div :first-child", "input[checked]", "li:has(b)", ":empty", "p, span"} {
		s := d.Find(q)
		fmt.Println(q, s.Length(), strings.Join(s.Map(func(_ int, s *goquery.Selection) string { return goquery.NodeName(s) + "=" + s.Text() }), ","))
	}
	fmt.Println(d.Find("[[").Length())
	first := d.Find("li").First()
	fmt.Println(first.Next().Text(), first.Siblings().Length(), first.Parent().AttrOr("id", "none"), first.Closest("body").Length(), first.NextUntil(".last").Length(), first.Index())
	first.AddClass("new").RemoveClass("first").SetAttr("title", `a"b`).AppendHtml("<i>!</i>").Find("b").ReplaceWithHtml("<em>em</em>")
	d.Find("li").Last().Remove()
	d.Find("span").WrapHtml("<section></section>").SetText("<text>")
	out, err := goquery.OuterHtml(d.Find("ul"))
	fmt.Println(out, err)
	fmt.Println(d.Find("div").Html())
	fmt.Println(d.Find("li").Filter(".new").End().Slice(0, 1).Is("[title]"), d.Find("li").Not(".new").Text())
	for i, s := range d.Find("a").EachIter() {
		fmt.Println(i, s.Text())
	}
}
