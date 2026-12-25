package main

import (
	"errors"
	"fmt"
	"os"
	"os/exec"
	"reflect"
	"runtime"
	"sync"
	"sync/atomic"
	"syscall"
	"time"
	"unique"
	"weak"
)

type shape interface{ area() int }
type square struct{ side int }

func (s square) area() int { return s.side * s.side }

var sink atomic.Value

func functions(n int) {
	f := func() int { return n }
	sink.Store(fmt.Sprintf("%p", f))
	sink.Store(runtime.FuncForPC(reflect.ValueOf(f).Pointer()).Name())
}

func reflects(n int) {
	t := reflect.TypeOf([]int{n})
	m := reflect.MakeMap(reflect.TypeOf(map[string][]int{}))
	m.SetMapIndex(reflect.ValueOf("k"), reflect.New(t).Elem())
	var s any = square{n}
	if s.(shape).area() != n*n {
		panic("area")
	}
}

func memory(n int) {
	p := &square{n}
	runtime.SetFinalizer(p, func(*square) {})
	w := weak.Make(p)
	h := unique.Make(fmt.Sprint(n % 1000))
	_ = w.Value()
	_ = h.Value()
	if n%200 == 0 {
		runtime.GC()
	}
}

func waits(n int) {
	c := make(chan int)
	go func() { c <- n }()
	select {
	case <-c:
	case <-time.After(time.Second):
	}
	time.Sleep(time.Microsecond)
}

func panics(n int) {
	defer func() {
		recover()
		runtime.Callers(0, make([]uintptr, 20))
	}()
	panic(n)
}

func start(i int) error {
	c := exec.Command("/bin/sh", "-c", "echo $A; pwd")
	c.Env = []string{fmt.Sprintf("A=%d", i)}
	c.Dir = "/"
	want := fmt.Sprintf("%d\n/\n", i)
	switch i % 8 {
	case 0:
		c.SysProcAttr = &syscall.SysProcAttr{Setsid: true}
	case 1:
		c.SysProcAttr = &syscall.SysProcAttr{Setpgid: true}
	case 2:
		c.ExtraFiles = []*os.File{os.Stdin, os.Stdout, os.Stderr, os.Stdin}
	case 3:
		cred := &syscall.Credential{Uid: uint32(os.Getuid()), Gid: uint32(os.Getgid()), NoSetGroups: true}
		c.SysProcAttr = &syscall.SysProcAttr{Credential: cred}
	case 4:
		c.Path = "/no/such/program"
		if err := c.Run(); !errors.Is(err, os.ErrNotExist) {
			return fmt.Errorf("missing program: %v", err)
		}
		return nil
	case 5:
		c.Dir = "/no/such/folder"
		if err := c.Run(); !errors.Is(err, os.ErrNotExist) {
			return fmt.Errorf("missing folder: %v", err)
		}
		return nil
	case 6:
		c.SysProcAttr = &syscall.SysProcAttr{Setctty: true, Setsid: true, Ctty: 0}
		if err := c.Run(); !errors.Is(err, syscall.ENOTTY) && !errors.Is(err, syscall.ENODEV) {
			return fmt.Errorf("no terminal: %v", err)
		}
		return nil
	case 7:
		c = exec.Command("/bin/sh", "-c", "exit 7")
		var exit *exec.ExitError
		if err := c.Run(); !errors.As(err, &exit) || exit.ExitCode() != 7 {
			return fmt.Errorf("exit code: %v", err)
		}
		return nil
	}
	out, err := c.CombinedOutput()
	if err != nil || string(out) != want {
		return fmt.Errorf("case %d: %q %v", i%8, out, err)
	}
	return nil
}

func main() {
	var stop atomic.Bool
	var busy, workers sync.WaitGroup
	for _, f := range []func(int){functions, functions, reflects, memory, waits, panics} {
		busy.Go(func() {
			for n := 0; !stop.Load(); n++ {
				f(n)
			}
		})
	}
	var failed atomic.Int64
	for worker := range 4 {
		workers.Go(func() {
			for i := range 100 {
				if err := start(worker*100 + i); err != nil && failed.Add(1) < 4 {
					fmt.Println(err)
				}
			}
		})
	}
	workers.Wait()
	stop.Store(true)
	busy.Wait()
	fmt.Println("done", failed.Load())
}
