package main

import (
	"fmt"
)

const txt = "ok"

type Label struct{ Text string }

func main() { s := Label{txt}; fmt.Println(s.Text, txt == s.Text) }
