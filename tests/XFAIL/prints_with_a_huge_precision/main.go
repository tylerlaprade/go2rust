package main

import (
	"fmt"

	"test/widest"
)

func main() {
	for _, text := range append(widest.Texts(),
		fmt.Sprintf("%.65536f", 1.5),
		fmt.Sprintf("%.70000f", 1.5),
		fmt.Sprintf("%.70000e", 0.1),
		fmt.Sprintf("%70000d", 7),
		fmt.Sprintf("%.70000d", 7),
	) {
		fmt.Println(len(text), text[:3], text[len(text)-3:])
	}
}
