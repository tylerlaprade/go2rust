package main

import (
	"bufio"
	"errors"
	"fmt"
	"net"
	"os"
	"os/exec"
	"strings"
	"time"
)

func main() {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	go func() {
		for {
			c, err := l.Accept()
			if err != nil {
				fmt.Println("accept stopped:", errors.Is(err, net.ErrClosed))
				return
			}
			go func(c net.Conn) {
				defer c.Close()
				r := bufio.NewReader(c)
				for {
					line, err := r.ReadString('\n')
					if err != nil {
						return
					}
					fmt.Fprintf(c, "echo %s", strings.ToUpper(line))
				}
			}(c)
		}
	}()

	c, err := net.Dial("tcp", l.Addr().String())
	if err != nil {
		panic(err)
	}
	r := bufio.NewReader(c)
	for _, w := range []string{"one", "two"} {
		fmt.Fprintf(c, "%s\n", w)
		resp, _ := r.ReadString('\n')
		fmt.Print(resp)
	}
	// A read with nothing to read times out at its deadline.
	c.SetReadDeadline(time.Now().Add(30 * time.Millisecond))
	start := time.Now()
	_, err = r.ReadString('\n')
	var ne net.Error
	fmt.Println(errors.As(err, &ne) && ne.Timeout(), errors.Is(err, os.ErrDeadlineExceeded), time.Since(start) < time.Second)

	// A deadline moved earlier wakes a blocked read.
	c.SetReadDeadline(time.Time{})
	done := make(chan error)
	go func() {
		_, err := r.ReadString('\n')
		done <- err
	}()
	time.Sleep(20 * time.Millisecond)
	c.SetReadDeadline(time.Now())
	select {
	case err := <-done:
		fmt.Println("woken:", errors.Is(err, os.ErrDeadlineExceeded))
	case <-time.After(2 * time.Second):
		fmt.Println("not woken")
	}
	c.Close()
	l.Close()
	time.Sleep(20 * time.Millisecond)

	// Pipes to a child process.
	cmd := exec.Command("sh", "-c", "read x; echo got $x; echo err >&2")
	cmd.Stdin = strings.NewReader("hi\n")
	var out, errb strings.Builder
	cmd.Stdout, cmd.Stderr = &out, &errb
	fmt.Println(cmd.Run(), strings.TrimSpace(out.String()), strings.TrimSpace(errb.String()))
	pr, pw, _ := os.Pipe()
	go func() { pw.Write([]byte("through a pipe")); pw.Close() }()
	b := make([]byte, 64)
	n, _ := pr.Read(b)
	fmt.Println(string(b[:n]))
}
