package main

import (
	"fmt"
	"os"
	"syscall"
	"time"
	_ "time/tzdata"
)

func main() {
	when := time.Date(2024, time.July, 4, 12, 0, 0, 0, time.UTC)

	noNewFiles := syscall.Rlimit{Cur: 3, Max: 3}
	if err := syscall.Setrlimit(syscall.RLIMIT_NOFILE, &noNewFiles); err != nil {
		fmt.Println(err)
	}
	_, err := os.Open("main.go")
	fmt.Println(err)

	for _, name := range []string{"America/New_York", "Asia/Kolkata", "Australia/Lord_Howe"} {
		zone, err := time.LoadLocation(name)
		if err != nil {
			fmt.Println(err)
			continue
		}
		fmt.Println(when.In(zone).Format(time.RFC1123Z), zone)
	}
	_, err = time.LoadLocation("Nowhere/Land")
	fmt.Println(err != nil)
}
