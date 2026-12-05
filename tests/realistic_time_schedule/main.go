package main

import (
	"fmt"
	"sort"
	"strings"
	"time"
)

type Shift struct {
	Worker string
	Start  time.Time
	Length time.Duration
}

func (s Shift) End() time.Time { return s.Start.Add(s.Length) }

func (s Shift) Overlaps(o Shift) bool {
	return s.Start.Before(o.End()) && o.Start.Before(s.End())
}

func main() {
	base := time.Date(2024, time.February, 27, 9, 0, 0, 0, time.UTC)
	shifts := []Shift{
		{"ana", base, 8 * time.Hour},
		{"bo", base.Add(6 * time.Hour), 90 * time.Minute},
		{"cy", base.AddDate(0, 0, 2).Add(-3 * time.Hour), 10*time.Hour + 30*time.Minute},
		{"ana", base.AddDate(0, 0, 3), 4*time.Hour + 15*time.Minute + 30*time.Second},
	}
	sort.Slice(shifts, func(i, j int) bool { return shifts[i].Start.Before(shifts[j].Start) })
	total := map[string]time.Duration{}
	for _, s := range shifts {
		total[s.Worker] += s.Length
		fmt.Printf("%-4s %s -> %s (%v, %s)\n", s.Worker, s.Start.Format("Mon Jan 2 15:04"), s.End().Format(time.Kitchen), s.Length, s.Start.Weekday())
	}
	for i := 0; i < len(shifts); i++ {
		for j := i + 1; j < len(shifts); j++ {
			if shifts[i].Overlaps(shifts[j]) {
				fmt.Println("overlap:", shifts[i].Worker, shifts[j].Worker, shifts[j].Start.Sub(shifts[i].Start))
			}
		}
	}
	names := make([]string, 0, len(total))
	for n := range total {
		names = append(names, n)
	}
	sort.Strings(names)
	for _, n := range names {
		d := total[n]
		fmt.Printf("%s: %v = %.2fh = %dm\n", n, d, d.Hours(), int(d.Minutes()))
	}
	leap := time.Date(2024, time.February, 28, 23, 30, 0, 0, time.UTC).Add(time.Hour)
	fmt.Println(leap.Format("2006-01-02 15:04:05"), leap.YearDay(), leap.Month(), leap.Day())
	d, err := time.ParseDuration("1h15m30.5s")
	fmt.Println(d, err, d.Round(time.Minute), d.Truncate(time.Hour), d.Seconds())
	_, err = time.ParseDuration("abc")
	fmt.Println(err)
	t, err := time.Parse("2006-01-02", "2024-03-01")
	fmt.Println(t.Sub(base).Round(time.Hour), err, t.Equal(base), t.After(base))
	var sb strings.Builder
	for wd := time.Sunday; wd <= time.Saturday; wd++ {
		sb.WriteString(wd.String()[:2])
	}
	fmt.Println(sb.String(), time.Duration(1500)*time.Millisecond, time.Duration(0), -2*time.Second)
}
