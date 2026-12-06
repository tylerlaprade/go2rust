// %T of errors made in goroutines names the imported packages' error types.
package main

import (
	"fmt"
	"strconv"
	"time"
)

func main() {
	results := make(chan error)
	go func() {
		_, err := strconv.ParseInt("999999999999999999999", 10, 64)
		results <- err
	}()
	go func() {
		_, err := time.ParseDuration("5 parsecs")
		results <- err
	}()
	got := map[string]bool{}
	for i := 0; i < 2; i++ {
		got[fmt.Sprintf("%T", <-results)] = true
	}
	fmt.Println(len(got), got["*strconv.NumError"], got["*errors.errorString"])
	done := make(chan string)
	go func() {
		_, err := time.Parse(time.RFC3339, "yesterday")
		done <- fmt.Sprintf("%T: %v", err, err)
	}()
	fmt.Println(<-done)
}
