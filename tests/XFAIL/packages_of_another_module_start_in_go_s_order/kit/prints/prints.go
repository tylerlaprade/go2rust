package prints

import "fmt"

var Written, _ = fmt.Println("prints: a variable's value")

func init() {
	fmt.Println("prints: init")
}
