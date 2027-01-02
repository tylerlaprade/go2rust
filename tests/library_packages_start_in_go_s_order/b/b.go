package b

import (
	_ "example/a"
	"fmt"
	"unicode"
)

func init() { fmt.Println("b", unicode.Is(unicode.Han, '世'), len(unicode.Scripts) > 100) }
