package main

import "fmt"

// A comment may turn its text ‮gnaw‬ around, and join a‍b.
type Label struct {
	Text string `note:"⁧tag⁩"`
}

/* So may a block, ⁦here⁩. */
const Turned = "ab‮cd‬"

func main() {
	l := Label{Text: "x⁧y⁩z"} // and one ‭beside‬ the code
	fmt.Println(len(Turned), Turned == "ab\u202ecd\u202c", len(l.Text), l.Text == "x\u2067y\u2069z")
	fmt.Printf("%q %q %+q\n", Turned, l.Text, "a‍b c\ufeffd́e")
	fmt.Println(len(`raw‪one‬`), []byte("؜‎‏"))
	switch l.Text {
	case "x⁧y⁩z":
		fmt.Println("same") /* the last ‫one‬ */
	}
}
