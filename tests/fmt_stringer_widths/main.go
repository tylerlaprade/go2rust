// fmt pads and cuts the text of a String or Error method as it does a
// string's: "%-9s" of time.Friday is "Friday   ", for the program's own
// types, the standard library's, and errors alike.
package main

import (
	"errors"
	"fmt"
	"time"
)

type Level int

func (l Level) String() string { return [...]string{"low", "mid", "high"}[l] }

type Oops struct{ Code int }

func (o Oops) Error() string { return fmt.Sprintf("oops %d", o.Code) }

func main() {
	fmt.Printf("%-4s|%4s|%.2v|\n", Level(2), Level(0), Level(1))
	fmt.Printf("%-9s|%v\n", time.Friday, []string{"a"})
	s := fmt.Sprintf("%-4s|%4s", Level(2), Level(0))
	fmt.Println(s, len(s))
	var err error = Oops{7}
	fmt.Printf("%-10v|%10s|\n", err, errors.New("plain"))
	fmt.Printf("%8v|%-8v|\n", Oops{1}, 90*time.Second)
	fmt.Println(fmt.Sprintf("%6s|%-6s|", Level(1), time.Monday))
}
