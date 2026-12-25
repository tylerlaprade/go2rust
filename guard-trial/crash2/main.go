package main

import (
	"fmt"
	"iter"
	"os"
	"runtime"
	"sync"
	"time"
)

type slowError struct{ ready chan bool }

func (e slowError) Error() string {
	close(e.ready)
	select {}
}

type loudError struct{ ready chan bool }

func (e loudError) Error() string {
	close(e.ready)
	panic("inside Error")
}

type exitError struct{ ready chan bool }

func (e exitError) Error() string {
	close(e.ready)
	os.Exit(5)
	return ""
}

func seq(ready chan bool) iter.Seq[int] {
	return func(yield func(int) bool) {
		defer close(ready)
		yield(1)
		panic("in the sequence")
	}
}

func main() {
	ready := make(chan bool)
	switch os.Args[1] {
	case "pull-held":
		go func() {
			defer func() { recover() }()
			next, _ := iter.Pull(seq(ready))
			next()
			next()
		}()
		<-ready
	case "pull-crash":
		go func() {
			next, _ := iter.Pull(seq(ready))
			next()
			next()
		}()
		<-ready
	case "pull-stop":
		next, stop := iter.Pull(func(yield func(int) bool) {
			defer func() { recover() }()
			defer panic("on stop")
			yield(1)
		})
		next()
		stop()
	case "pull-stop-panics-main-recovers":
		func() {
			defer func() { fmt.Println("recovered", recover()) }()
			_, stop := iter.Pull(seq(ready))
			next, stop2 := iter.Pull(seq(ready))
			next()
			stop()
			stop2()
		}()
	case "blocked-error":
		go func() { panic(slowError{ready}) }()
		<-ready
	case "panicking-error":
		go func() { panic(loudError{ready}) }()
		<-ready
	case "exiting-error":
		go func() { panic(exitError{ready}) }()
		<-ready
		time.Sleep(time.Second)
	case "once-func":
		f := sync.OnceFunc(func() { panic("once") })
		for range 2 {
			func() {
				defer func() { fmt.Println("recovered", recover()) }()
				f()
			}()
		}
	case "after-func":
		time.AfterFunc(0, func() {
			defer close(ready)
			panic("timer")
		})
		<-ready
	case "goexit-replaces":
		go func() {
			defer close(ready)
			defer runtime.Goexit()
			panic("replaced")
		}()
		<-ready
	case "main-recovers":
		func() {
			defer func() { recover() }()
			panic("mine")
		}()
	case "repanic":
		go func() {
			defer close(ready)
			defer func() { panic(recover()) }()
			panic("again")
		}()
		<-ready
	case "recover-then-block":
		go func() {
			defer func() {
				recover()
				close(ready)
				select {}
			}()
			panic("recovered")
		}()
		<-ready
	case "inner-recovered-then-block":
		go func() {
			defer func() {
				func() {
					defer func() { recover() }()
					panic("inner")
				}()
				close(ready)
				select {}
			}()
			panic("outer")
		}()
		<-ready
	case "waitgroup-go":
		var wg sync.WaitGroup
		wg.Go(func() { panic("in Go") })
		wg.Wait()
	case "hundred":
		var wg sync.WaitGroup
		wg.Add(100)
		for range 100 {
			go func() {
				defer wg.Done()
				defer func() { recover() }()
				panic("many")
			}()
		}
		wg.Wait()
	case "hundred-crash":
		var wg sync.WaitGroup
		wg.Add(100)
		for range 100 {
			go func() {
				defer wg.Done()
				panic("many")
			}()
		}
		wg.Wait()
	case "defer-yields":
		go func() {
			defer func() {
				close(ready)
				for range 100 {
					runtime.Gosched()
				}
			}()
			panic("yields")
		}()
		<-ready
	case "maxprocs-spin":
		runtime.GOMAXPROCS(1)
		go func() {
			defer func() {
				close(ready)
				for start := time.Now(); time.Since(start) < 50*time.Millisecond; {
				}
			}()
			panic("spins")
		}()
		<-ready
	}
	fmt.Println("main finished")
}
