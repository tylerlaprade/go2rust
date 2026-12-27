package main

import (
	"fmt"
	"os"
	"os/exec"
	"os/signal"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"syscall"
	"time"
)

var signals = []struct {
	name string
	sig  syscall.Signal
}{
	{"HUP", syscall.SIGHUP}, {"INT", syscall.SIGINT}, {"QUIT", syscall.SIGQUIT}, {"ILL", syscall.SIGILL},
	{"TRAP", syscall.SIGTRAP}, {"ABRT", syscall.SIGABRT}, {"FPE", syscall.SIGFPE}, {"SYS", syscall.SIGSYS},
	{"USR1", syscall.SIGUSR1}, {"USR2", syscall.SIGUSR2}, {"PIPE", syscall.SIGPIPE}, {"ALRM", syscall.SIGALRM},
	{"TERM", syscall.SIGTERM}, {"CHLD", syscall.SIGCHLD}, {"CONT", syscall.SIGCONT}, {"TSTP", syscall.SIGTSTP},
	{"TTIN", syscall.SIGTTIN}, {"TTOU", syscall.SIGTTOU}, {"URG", syscall.SIGURG}, {"XCPU", syscall.SIGXCPU},
	{"XFSZ", syscall.SIGXFSZ}, {"VTALRM", syscall.SIGVTALRM}, {"PROF", syscall.SIGPROF}, {"WINCH", syscall.SIGWINCH},
	{"IO", syscall.SIGIO},
}

var told = []struct {
	name string
	tell func(chan os.Signal, os.Signal)
}{
	{"nothing", func(chan os.Signal, os.Signal) {}},
	{"notify", func(c chan os.Signal, s os.Signal) { signal.Notify(c, s) }},
	{"notify, stop", func(c chan os.Signal, s os.Signal) { signal.Notify(c, s); signal.Stop(c) }},
	{"ignore", func(_ chan os.Signal, s os.Signal) { signal.Ignore(s) }},
	{"ignore, notify", func(c chan os.Signal, s os.Signal) { signal.Ignore(s); signal.Notify(c, s) }},
	{"ignore, reset", func(_ chan os.Signal, s os.Signal) { signal.Ignore(s); signal.Reset(s) }},
	{"ignore, notify, stop", func(c chan os.Signal, s os.Signal) { signal.Ignore(s); signal.Notify(c, s); signal.Stop(c) }},
	{"reset", func(_ chan os.Signal, s os.Signal) { signal.Reset(s) }},
}

var onAMac = func() map[string]string {
	same := map[string]string{}
	const illegal = "; exit status 2 SIGILL: illegal instruction"
	for _, before := range []string{"", "ignored by the parent, "} {
		same["ILL, "+before+"notify: false false "+illegal] = "received true; <nil>"
		same["ILL, "+before+"ignore: false true "+illegal] = "goes on; <nil>"
		same["ILL, "+before+"ignore, notify: false false "+illegal] = "received true; <nil>"
		same["ILL, "+before+"ignore, reset: false true "+illegal] = "goes on; <nil>"
		same["PIPE, "+before+"notify: false false goes on; <nil>"] = "received true; <nil>"
		same["PIPE, "+before+"ignore, notify: false false goes on; <nil>"] = "received true; <nil>"
	}
	return same
}()

func stops(s os.Signal, how string) bool {
	switch s {
	case syscall.SIGTSTP, syscall.SIGTTIN, syscall.SIGTTOU:
		return how == "nothing" || how == "reset"
	}
	return false
}

func endsAShellEverywhere(s os.Signal) bool {
	return !stops(s, "nothing") && s != syscall.SIGIO
}

func tell(c chan os.Signal, s os.Signal, how string) {
	for _, t := range told {
		if t.name == how {
			t.tell(c, s)
		}
	}
}

func child(s syscall.Signal, how string) {
	c := make(chan os.Signal, 10)
	if first, ok := strings.CutPrefix(how, "a closed standard output, "); ok {
		tell(c, s, first)
		_, err := fmt.Println()
		fmt.Fprint(os.Stderr, err)
		if strings.HasSuffix(first, "notify") {
			fmt.Fprint(os.Stderr, "; received ", <-c == s)
		}
		return
	}
	if first, ok := strings.CutPrefix(how, "a child after "); ok {
		how = first
		defer func() {
			fmt.Print(outcome(exec.Command("/bin/sh", "-c", "kill -s "+os.Args[1]+" $$; echo goes on")))
		}()
	}
	fmt.Print(signal.Ignored(s), " ")
	tell(c, s, how)
	if strings.HasSuffix(how, "stop") {
		for len(c) > 0 {
			<-c
		}
	}
	fmt.Print(signal.Ignored(s), " ")
	if how == "a closed pipe" {
		signal.Reset()
		fmt.Print(writeToAClosedPipe())
		return
	}
	if how != os.Args[2] {
		return
	}
	if len(os.Args) > 3 {
		sendToThisThread(s)
	} else if s == syscall.SIGPIPE {
		writeToAClosedPipe()
	} else {
		syscall.Kill(syscall.Getpid(), s)
	}
	if strings.HasSuffix(how, "notify") {
		last := syscall.SIGUSR2
		if s == last {
			last = syscall.SIGUSR1
		}
		d := make(chan os.Signal, 1)
		signal.Notify(d, last)
		time.Sleep(10 * time.Millisecond)
		syscall.Kill(syscall.Getpid(), last)
		<-d
	}
	time.Sleep(200 * time.Millisecond)
	select {
	case got := <-c:
		fmt.Print("received ", got == s)
	default:
		fmt.Print("goes on")
	}
}

func nameOf(sent syscall.Signal) string {
	for _, s := range signals {
		if s.sig == sent {
			return s.name
		}
	}
	return fmt.Sprint(int(sent))
}

func outcome(cmd *exec.Cmd) string {
	var out, errs strings.Builder
	cmd.Stderr = &errs
	if cmd.Stdout == nil {
		cmd.Stdout = &out
	}
	err := cmd.Run()
	first, _, _ := strings.Cut(errs.String(), "\n")
	how := strings.Replace(fmt.Sprint(err), "waitid:", "wait:", 1)
	if ended, ok := err.(*exec.ExitError); ok && ended.Sys().(syscall.WaitStatus).Signaled() {
		how = "ended by " + nameOf(ended.Sys().(syscall.WaitStatus).Signal())
	}
	return strings.TrimSpace(fmt.Sprintf("%s; %s %s", out.String(), how, first))
}

func writeToAClosedPipe() error {
	var p [2]int
	syscall.Pipe(p[:])
	syscall.Close(p[0])
	_, err := syscall.Write(p[1], []byte("x"))
	return err
}

func sendToThisThread(s syscall.Signal) {
	gettid, tgkill := uintptr(186), uintptr(234)
	if runtime.GOARCH == "arm64" {
		gettid, tgkill = 178, 131
	}
	thread, _, _ := syscall.RawSyscall(gettid, 0, 0, 0)
	syscall.RawSyscall(tgkill, uintptr(syscall.Getpid()), thread, uintptr(s))
}

func onLinuxOnly() {
	const goesOn, received = "false false goes on; <nil>", "false false received true; <nil>"
	for _, c := range []struct {
		sig                   int
		nothing, notify, stop string
	}{
		{16, "false false ; exit status 2 SIGSTKFLT: stack fault", received, "false false ; exit status 2 SIGSTKFLT: stack fault"},
		{24, goesOn, received, goesOn},
		{30, goesOn, received, goesOn},
		{34, "false false ; ended by 34", "false false ; ended by 34", "false false ; ended by 34"},
		{35, goesOn, received, goesOn},
		{64, goesOn, received, goesOn},
	} {
		for how, want := range map[string]string{"nothing": c.nothing, "notify": c.notify, "notify, stop": c.stop, "ignore": strings.Replace(goesOn, "false goes", "true goes", 1), "ignore, notify": c.notify} {
			if c.sig == 34 {
				want = strings.Replace(c.nothing, "false ;", fmt.Sprint(how == "ignore")+" ;", 1)
			}
			if got := outcome(exec.Command(os.Args[0], fmt.Sprint(c.sig), how)); got != want {
				fmt.Printf("%d, %s: %s\n", c.sig, how, got)
			}
			if got := outcome(exec.Command(os.Args[0], fmt.Sprint(c.sig), how, "to this thread")); got != want {
				fmt.Printf("%d to this thread, %s: %s\n", c.sig, how, got)
			}
		}
	}
}

func main() {
	if len(os.Args) > 2 {
		for _, s := range signals {
			if s.name == os.Args[1] {
				child(s.sig, os.Args[2])
				return
			}
		}
		number, _ := strconv.Atoi(os.Args[1])
		child(syscall.Signal(number), os.Args[2])
		return
	}
	signal.Notify(make(chan os.Signal, 1), syscall.SIGHUP, syscall.SIGINT, syscall.SIGQUIT)
	var wait sync.WaitGroup
	running := make(chan bool, 8*runtime.NumCPU())
	var lines []*string
	start := func(name string, cmd *exec.Cmd) {
		line := new(string)
		lines = append(lines, line)
		wait.Add(1)
		go func() {
			defer wait.Done()
			running <- true
			*line = name + ": " + outcome(cmd)
			<-running
		}()
	}
	for _, s := range signals {
		for _, t := range told {
			if stops(s.sig, t.name) {
				continue
			}
			start(s.name+", "+t.name, exec.Command(os.Args[0], s.name, t.name))
			if how := "a child after " + t.name; endsAShellEverywhere(s.sig) || strings.HasPrefix(t.name, "ignore") && t.name != "ignore, notify" && t.name != "ignore, notify, stop" {
				start(s.name+", "+how, exec.Command(os.Args[0], s.name, how))
			}
			start(s.name+", ignored by the parent, "+t.name, exec.Command("/bin/sh", "-c", `trap "" `+s.name+`; exec "$0" "$1" "$2"`, os.Args[0], s.name, t.name))
		}
	}
	for _, t := range told {
		how := "a closed standard output, " + t.name
		cmd := exec.Command(os.Args[0], "PIPE", how)
		read, write, _ := os.Pipe()
		read.Close()
		cmd.Stdout = write
		start("PIPE, "+how, cmd)
	}
	start("signal 0", exec.Command(os.Args[0], "0", "ignore"))
	start("a closed pipe", exec.Command(os.Args[0], "PIPE", "a closed pipe"))
	wait.Wait()
	for _, l := range lines {
		if onLinux, ok := onAMac[*l]; ok && runtime.GOOS == "darwin" {
			fmt.Println(strings.TrimSuffix(strings.TrimSuffix(*l, "; exit status 2 SIGILL: illegal instruction"), "goes on; <nil>") + onLinux)
			continue
		}
		fmt.Println(*l)
	}
	if runtime.GOOS == "linux" {
		onLinuxOnly()
	}
}
