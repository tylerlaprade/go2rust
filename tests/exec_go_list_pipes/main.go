package main

import (
	"bytes"
	"fmt"
	"os/exec"
)

func main() {
	results := make(chan bool, 2)
	for range 2 {
		go func() {
			out, err := exec.Command("go", "list", "-deps", "-json", "net/http").Output()
			results <- err == nil && len(out) > 65536 && bytes.Contains(out, []byte(`"ImportPath": "net/http"`))
		}()
	}
	fmt.Println(<-results, <-results)
}
