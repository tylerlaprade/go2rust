package main

import (
	"fmt"
	"html"
)

func main() {
	inputs := []string{
		`<a href="x">&'</a>`,
		"plain text",
		"Tom & Jerry's \"cartoon\" <b>",
	}
	for _, s := range inputs {
		escaped := html.EscapeString(s)
		fmt.Println(escaped)
		fmt.Println(html.UnescapeString(escaped) == s)
	}
	for _, s := range []string{
		"&lt;p&gt; &amp;amp; &quot;q&quot; &#39;s&#39;",
		"&eacute;t&eacute; &copy; 2024 &mdash; &euro;5 &hellip;",
		"&#65;&#x42;&#x43; &#128512; &#xZZ; &unknown; &amp",
		"&NotEqualTilde; &acE; &lt",
		"no entities here",
	} {
		fmt.Println(html.UnescapeString(s))
	}
}
