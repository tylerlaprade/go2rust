// log translated from source: the standard logger's prefix, flags and
// output, errors and values of the program's own types as operands, a
// Logger of its own on a bytes.Buffer with Lmsgprefix, a Logger held in a
// struct, the date and time header's shape, Panicf recovered, and Fatalln,
// which exits with status 1 without running deferred calls.
package main

import (
	"bytes"
	"errors"
	"fmt"
	"log"
	"os"
	"strconv"
	"strings"
)

type point struct{ x, y int }

type codeError struct{ code int }

func (e *codeError) Error() string { return "code " + strconv.Itoa(e.code) }

type server struct {
	name   string
	logger *log.Logger
}

func (s *server) handle(path string) {
	s.logger.Printf("handling %s", path)
}

func main() {
	log.SetFlags(0)
	log.Println("to stderr first")
	log.SetOutput(os.Stdout)
	log.Println("starting", 3, "workers")
	log.SetPrefix("[main] ")
	log.Printf("ratio %.2f", 2.0/3)
	log.Print("no newline")
	err := fmt.Errorf("loading: %w", &codeError{7})
	log.Println("failed:", err, point{1, 2}, []string{"a"}, map[string]int{"k": 1})
	log.Printf("%v|%+v|%T|%q", errors.Unwrap(err), point{3, 4}, point{}, "q")
	_, err = strconv.Atoi("x")
	log.Print(err)
	fmt.Println(log.Prefix(), log.Flags())

	var buf bytes.Buffer
	l := log.New(&buf, "buf: ", log.Lmsgprefix)
	l.Println("first")
	l.SetPrefix("BUF ")
	l.Printf("second %d", 2)
	fmt.Print(buf.String())

	var stamped bytes.Buffer
	ts := log.New(&stamped, "", log.LstdFlags|log.Lmicroseconds|log.LUTC)
	ts.Print("event")
	line := strings.TrimSuffix(stamped.String(), "\n")
	fmt.Println(len(line), string(line[4]), string(line[7]), string(line[13]), string(line[16]), string(line[19]), strings.HasSuffix(line, " event"))

	s := &server{name: "api", logger: log.New(os.Stdout, "api: ", 0)}
	s.handle("/users")
	s.logger.Writer().Write([]byte("raw write\n"))
	s.logger.Output(1, "through Output")

	defer fmt.Println("not printed: Fatalln exits at once")
	func() {
		defer func() {
			r := recover()
			fmt.Println("recovered:", r)
		}()
		log.Panicf("bad value %q", "x")
	}()
	log.Fatalln("fatal:", "bye")
}
