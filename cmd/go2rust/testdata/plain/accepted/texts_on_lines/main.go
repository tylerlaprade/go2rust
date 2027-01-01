package main

import (
	"fmt"
	"os"
	"strings"
)

type note struct {
	title, body string
	size        int
}

const help = `usage: tool [flags]

  -v	say "more"
  -q	say less\n
`

const plainly = `one {two}
three`

const joined = `first
second` + "\tthird\n" + help

const hidden = `zero​width
and a no-break space`

func broken(s string) bool { return strings.Contains(s, "\n") }

func pick(s string) string {
	switch s {
	case `a
b`:
		return "the two lines"
	}
	return `no
match`
}

func main() {
	n := note{title: "short", body: "a text that is long enough that no formatter could ever fit it into one line of a hundred characters", size: 3}
	if len(n.title) == 5 {
		for i := 0; i < 2; i++ {
			other := note{title: `"#
"##`, body: "another text that is long enough that no formatter could ever fit it into one line of a hundred characters", size: i}
			fmt.Println(other.title, other.body, other.size)
		}
	}
	fmt.Println(n.title, n.body, n.size)
	fmt.Print(help)
	fmt.Println(plainly, joined, hidden)
	fmt.Println(len(help), len(plainly), len(joined), len(hidden))
	fmt.Printf(`{name}	%s
  "size"  %d \d {%5d}
`, n.title, n.size, n.size)
	fmt.Fprintf(os.Stderr, `to "stderr"
%d
`, n.size)
	said := fmt.Sprintf(`%s
{}`, n.title)
	fmt.Println(said, broken(`
a
`), broken(said+`
"'\`), pick("a\nb"), pick(`
`))
	plain := `first
second
`
	plain += `third "
`
	fmt.Print(plain, `a "#
b`, "\n")
	fmt.Println('a' == '"', "it's // no comment /* here", '\'', `ends in a space 
here`)
	fmt.Println(strings.Contains(plain, `d
t`))
}
