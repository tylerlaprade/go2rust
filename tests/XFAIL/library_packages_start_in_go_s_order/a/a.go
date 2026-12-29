package a

import (
	"fmt"
	"os"
	"strings"
)

var R = strings.NewReplacer("a", "b")

func init() { fmt.Println("a", len(os.Args)) }

type T struct{ *strings.Reader }
