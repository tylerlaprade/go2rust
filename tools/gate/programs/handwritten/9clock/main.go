package main

import (
	"fmt"
	"os"
	"time"
)

func main() {
	os.Setenv("TZ", "America/New_York")
	noon := time.Date(2026, time.January, 1, 12, 0, 0, 0, time.Local)
	fmt.Println("noon in New York is 17:00 UTC:", noon.UTC().Hour() == 17)

	file, err := os.CreateTemp("", "clock")
	if err != nil {
		panic(err)
	}
	defer os.Remove(file.Name())
	info, err := file.Stat()
	if err != nil {
		panic(err)
	}
	fmt.Println("a new file is less than a minute old:", time.Since(info.ModTime()).Abs() < time.Minute)
}
