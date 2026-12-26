package main

import (
	"bytes"
	"fmt"

	"github.com/yuin/goldmark"
	"github.com/yuin/goldmark/ast"
	"github.com/yuin/goldmark/extension"
	"github.com/yuin/goldmark/parser"
	"github.com/yuin/goldmark/renderer/html"
	"github.com/yuin/goldmark/text"
)

const source = "# Title *it* {#own}\n\nSetext\n---\n\nA **bold** `co<de>` [link](/u \"t\") ![img](i.png) <https://x.example> \\*not\\*\nhard  \nbreak &copy; [ref][r]\n\n[r]: /ref 'R'\n\n1. one\n2. two\n   - nested\n   - [x] done\n   - [ ] todo\n\n> quote\n> > deeper\n\n```go\nfunc main() { a := \"<b>\" }\n```\n\n    indented\n\n| a | b |\n|:--|--:|\n| 1 | ~~2~~ |\n\n<div>raw</div>\n\nTerm\n: Meaning\n\nNote[^1] \"quotes\" -- and... www.example.com\n\n[^1]: The note.\n\n***\n\n* a\n\n* loose\n\nunclosed **bold and [link](\n"

func main() {
	for _, m := range []goldmark.Markdown{
		goldmark.New(),
		goldmark.New(goldmark.WithExtensions(extension.GFM, extension.Footnote, extension.DefinitionList, extension.Typographer), goldmark.WithParserOptions(parser.WithAutoHeadingID(), parser.WithAttribute()), goldmark.WithRendererOptions(html.WithUnsafe(), html.WithXHTML(), html.WithHardWraps())),
	} {
		var out bytes.Buffer
		fmt.Println(m.Convert([]byte(source), &out))
		fmt.Println(out.String())
	}
	doc := goldmark.DefaultParser().Parse(text.NewReader([]byte(source)))
	fmt.Println(ast.Walk(doc, func(n ast.Node, entering bool) (ast.WalkStatus, error) {
		if entering {
			fmt.Print(n.Kind(), " ")
		}
		if h, ok := n.(*ast.Heading); ok && entering {
			fmt.Print(h.Level, " ", string(h.Lines().Value([]byte(source))), " ")
			return ast.WalkSkipChildren, nil
		}
		return ast.WalkContinue, nil
	}))
}
