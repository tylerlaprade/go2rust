package main

import (
	"fmt"

	"example.com/app"
	"example.com/app/internal/a/b/c/d/e/f"
)

func main() {
	loud, err := f.Loud(app.Greeting("serve"))
	fmt.Println(loud, err)
	_, err = f.Loud("")
	fmt.Println(err == f.ErrEmpty)
}
