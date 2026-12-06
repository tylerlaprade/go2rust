package main

import (
	"fmt"
	"html"
	"sync"
)

func main() {
	inputs := []string{
		"&eacute;t&eacute; &copy; 2024",
		"&lt;b&gt;bold&lt;/b&gt; &amp; &quot;quoted&quot;",
		"&#128512; &#x263A; &hearts;",
		"&NotEqualTilde; &unknown;",
	}
	out := make([]string, len(inputs))
	var wg sync.WaitGroup
	for i, s := range inputs {
		wg.Add(1)
		go func(i int, s string) {
			defer wg.Done()
			u := html.UnescapeString(s)
			out[i] = u + " | " + html.EscapeString(u)
		}(i, s)
	}
	wg.Wait()
	for _, s := range out {
		fmt.Println(s)
	}
}
