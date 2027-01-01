package beta

import "fmt"

func Say(s string) string {
	fmt.Println("start", s)
	return s
}

var Name = Say("beta")
var hidden = Say("hidden")

func Hidden() string { return hidden }
