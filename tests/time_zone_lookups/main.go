package main

import (
	"fmt"
	"time"
)

// Each of these looks up the local time zone or loads one, through syscall:
// the TZ variable, then the zone files. The output does not depend on what
// the local zone is.
func main() {
	start := time.Now()
	stamp := start.Format("2006-01-02 15:04:05")
	fmt.Println(len(stamp), time.Since(start) < time.Minute, start.Location() == time.Local)

	t, err := time.Parse(time.RFC3339, "2023-12-31T23:59:59+02:00")
	_, offset := t.Zone()
	fmt.Println(t.UTC(), err, offset, t.Unix())

	instant := time.Date(2024, time.March, 10, 6, 30, 0, 0, time.UTC)
	for _, name := range []string{"UTC", "Asia/Kolkata", "America/New_York", "Europe/London", "Nowhere/City"} {
		loc, err := time.LoadLocation(name)
		if err != nil {
			fmt.Println("error:", err)
			continue
		}
		local := instant.In(loc)
		zone, off := local.Zone()
		fmt.Printf("%-16s %s %s %d\n", loc, local.Format("Mon Jan 2 15:04"), zone, off/60)
	}

	fixed := time.FixedZone("XST", -(3*3600 + 30*60))
	fmt.Println(instant.In(fixed).Format(time.RFC1123Z))
	d := time.Date(2024, time.November, 3, 12, 0, 0, 0, time.UTC).Sub(time.Date(2024, time.November, 2, 12, 0, 0, 0, time.UTC))
	fmt.Println(d)
}
