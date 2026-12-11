package main

import (
	"context"
	"fmt"
	"os"
	"os/signal"
	"syscall"
	"time"
)

func raise(s syscall.Signal) { syscall.Kill(os.Getpid(), s) }

func wait(c <-chan os.Signal) string {
	select {
	case s := <-c:
		return s.String()
	case <-time.After(300 * time.Millisecond):
		return "nothing"
	}
}

func main() {
	c := make(chan os.Signal, 4)
	signal.Notify(c, syscall.SIGUSR1, syscall.SIGUSR2)
	raise(syscall.SIGUSR1)
	fmt.Println("got", wait(c))
	raise(syscall.SIGUSR2)
	fmt.Println("got", wait(c))

	// Ignored: the process neither dies nor delivers it.
	signal.Ignore(syscall.SIGUSR2)
	fmt.Println("ignored", signal.Ignored(syscall.SIGUSR2), signal.Ignored(syscall.SIGUSR1))
	raise(syscall.SIGUSR2)
	fmt.Println("after ignore", wait(c))

	// Stopped: no more deliveries to c; Reset gives SIGUSR1 back its
	// default, which a second Notify then overrides.
	signal.Stop(c)
	d := make(chan os.Signal, 1)
	signal.Notify(d, syscall.SIGUSR1)
	raise(syscall.SIGUSR1)
	fmt.Println("d got", wait(d), "c got", wait(c))

	ctx, stop := signal.NotifyContext(context.Background(), syscall.SIGHUP)
	defer stop()
	raise(syscall.SIGHUP)
	select {
	case <-ctx.Done():
		fmt.Println("context done:", ctx.Err())
	case <-time.After(time.Second):
		fmt.Println("context not done")
	}
}
