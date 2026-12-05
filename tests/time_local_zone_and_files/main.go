package main

import (
	"fmt"
	"time"
)

// Formatting the current time and parsing a numeric offset look up the
// local time zone, and LoadLocation reads the zone files: syscall's Getenv,
// Open, Read, Seek and Close. The output does not depend on the local zone.
func main() {
	start := time.Now()
	stamp := start.Format("2006-01-02 15:04:05")
	fmt.Println(len(stamp), time.Since(start) < time.Minute, start.Location() == time.Local)

	for _, s := range []string{"2023-12-31T23:59:59+02:00", "2024-06-01T08:00:00-07:00", "2024-02-29T12:00:00Z", "not a time"} {
		t, err := time.Parse(time.RFC3339, s)
		if err != nil {
			fmt.Println("error:", err)
			continue
		}
		fmt.Println(t.Format(time.RFC3339), "=", t.UTC(), t.Unix())
	}

	instant := time.Date(2024, time.July, 4, 15, 0, 0, 0, time.UTC)
	for _, name := range []string{"UTC", "Asia/Kolkata", "Australia/Adelaide", "Nowhere/City", "../etc/passwd"} {
		loc, err := time.LoadLocation(name)
		if err != nil {
			fmt.Println("error:", err)
			continue
		}
		fmt.Println(instant.In(loc).Format("2006-01-02 15:04 MST -0700"), loc.String())
	}
}
