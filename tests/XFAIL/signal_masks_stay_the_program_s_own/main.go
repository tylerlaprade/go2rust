package main

import (
	"fmt"
	"os"
	"os/exec"
	"os/signal"
	"runtime"
	"strconv"
	"strings"
	"syscall"
	"time"
	"unsafe"
)

const every = ^uint64(0)

var onLinux = runtime.GOOS == "linux"

type call struct{ number, block, unblock, set uintptr }

func maskCall() call {
	switch {
	case !onLinux:
		return call{329, 1, 2, 3}
	case runtime.GOARCH == "arm64":
		return call{135, 0, 1, 2}
	default:
		return call{14, 0, 1, 2}
	}
}

func change(how uintptr, to *uint64) uint64 {
	var before uint64
	if _, _, e := syscall.RawSyscall6(maskCall().number, how, uintptr(unsafe.Pointer(to)), uintptr(unsafe.Pointer(&before)), 8, 0, 0); e != 0 {
		panic(e)
	}
	return before
}

func bit(s syscall.Signal) uint64 { return 1 << (s - 1) }

func block(mask uint64)   { change(maskCall().block, &mask) }
func unblock(mask uint64) { change(maskCall().unblock, &mask) }
func set(mask uint64)     { change(maskCall().set, &mask) }
func current() uint64     { return change(0, nil) }

var signals = []struct {
	name string
	sig  syscall.Signal
}{
	{"HUP", syscall.SIGHUP}, {"INT", syscall.SIGINT}, {"QUIT", syscall.SIGQUIT}, {"ILL", syscall.SIGILL},
	{"TRAP", syscall.SIGTRAP}, {"ABRT", syscall.SIGABRT}, {"BUS", syscall.SIGBUS}, {"FPE", syscall.SIGFPE},
	{"SEGV", syscall.SIGSEGV}, {"SYS", syscall.SIGSYS}, {"PIPE", syscall.SIGPIPE}, {"ALRM", syscall.SIGALRM},
	{"TERM", syscall.SIGTERM}, {"URG", syscall.SIGURG}, {"TSTP", syscall.SIGTSTP}, {"CONT", syscall.SIGCONT},
	{"CHLD", syscall.SIGCHLD}, {"TTIN", syscall.SIGTTIN}, {"TTOU", syscall.SIGTTOU}, {"IO", syscall.SIGIO},
	{"XCPU", syscall.SIGXCPU}, {"XFSZ", syscall.SIGXFSZ}, {"VTALRM", syscall.SIGVTALRM}, {"PROF", syscall.SIGPROF},
	{"WINCH", syscall.SIGWINCH}, {"USR1", syscall.SIGUSR1}, {"USR2", syscall.SIGUSR2},
}

func names(mask uint64) string {
	var in, out []string
	for _, s := range signals {
		if mask&bit(s.sig) != 0 {
			in = append(in, s.name)
		} else {
			out = append(out, s.name)
		}
	}
	switch {
	case len(out) == 0:
		return "everything"
	case len(in) > len(out):
		return "all but " + strings.Join(out, " ")
	default:
		return strings.Join(in, " ")
	}
}

func realTime(mask uint64) string {
	var in []string
	for _, s := range []syscall.Signal{34, 35, 63, 64} {
		if mask&bit(s) != 0 {
			in = append(in, strconv.Itoa(int(s)))
		}
	}
	return strings.Join(in, " ")
}

func linux(what, elsewhere string, f func() string) {
	got := elsewhere
	if onLinux {
		got = f()
	}
	fmt.Printf("%s (%s)\n", what, got)
}

func show(what, last string) {
	mask := current()
	fmt.Printf("%s (%s)\n", what, names(mask))
	linux("  and", last, func() string { return realTime(mask) })
}

var ignoredAtLaunch = func() (mask uint64) {
	for _, s := range signals {
		if signal.Ignored(s.sig) {
			mask |= bit(s.sig)
		}
	}
	return mask
}()

func child(what, blocks, last, ignores, lastIgnored string) {
	command := exec.Command("true")
	if onLinux {
		command = exec.Command("sed", "-n", "s/^SigBlk:.//p; s/^SigIgn:.//p", "/proc/self/status")
	}
	out, err := command.Output()
	fields := append(strings.Fields(string(out)), "", "")
	blocked, _ := strconv.ParseUint(fields[0], 16, 64)
	ignored, _ := strconv.ParseUint(fields[1], 16, 64)
	fmt.Println(what+":", strings.Replace(fmt.Sprint(err), "waitid:", "wait:", 1))
	linux("  a child blocks", blocks, func() string { return names(blocked) })
	linux("  and", last, func() string { return realTime(blocked) })
	linux("  ignores", ignores, func() string { return names(ignored &^ (bit(syscall.SIGPIPE) | ignoredAtLaunch)) })
	linux("  and", lastIgnored, func() string { return realTime(ignored) })
}

func collectWhile(f func()) {
	stop, stopped := make(chan bool), make(chan bool)
	for range 4 {
		go func() {
			defer func() { stopped <- true }()
			for {
				select {
				case <-stop:
					return
				default:
					_ = make([]byte, 1<<12)
				}
			}
		}()
	}
	f()
	for range 5 {
		runtime.GC()
	}
	close(stop)
	for range 4 {
		<-stopped
	}
}

func locked(f func()) {
	done := make(chan bool)
	go func() {
		runtime.LockOSThread()
		f()
		close(done)
	}()
	<-done
}

func again(mask uint64, blocks, last string) {
	exe, err := os.Executable()
	if err != nil {
		panic(err)
	}
	locked(func() {
		set(mask)
		panic(syscall.Exec(exe, []string{exe, "in main", blocks, last}, os.Environ()))
	})
}

func run(what string) {
	exe, err := os.Executable()
	if err != nil {
		panic(err)
	}
	out, err := exec.Command(exe, what).CombinedOutput()
	fmt.Printf("%s: %v\n%s", what, err, out)
}

func waiting(mask uint64) {
	if !onLinux {
		return
	}
	poll, sleep := uintptr(271), [2]int64{0, 50e6}
	pselect, epoll, epollCreate := uintptr(270), uintptr(281), uintptr(291)
	if runtime.GOARCH == "arm64" {
		poll, pselect, epoll, epollCreate = 73, 72, 22, 20
	}
	fd, _, _ := syscall.Syscall(epollCreate, 0, 0, 0)
	var events [12]byte
	both := struct {
		mask *uint64
		size uintptr
	}{&mask, 8}
	for _, how := range []func() syscall.Errno{
		func() syscall.Errno {
			_, _, e := syscall.Syscall6(poll, 0, 0, uintptr(unsafe.Pointer(&sleep)), uintptr(unsafe.Pointer(&mask)), 8, 0)
			return e
		},
		func() syscall.Errno {
			_, _, e := syscall.Syscall6(pselect, 0, 0, 0, 0, uintptr(unsafe.Pointer(&sleep)), uintptr(unsafe.Pointer(&both)))
			return e
		},
		func() syscall.Errno {
			_, _, e := syscall.Syscall6(epoll, fd, uintptr(unsafe.Pointer(&events)), 1, 50, uintptr(unsafe.Pointer(&mask)), 8)
			return e
		},
	} {
		done := make(chan syscall.Errno)
		go func() { done <- how() }()
		collectWhile(func() { time.Sleep(5 * time.Millisecond) })
		if e := <-done; e != 0 && e != syscall.EINTR {
			fmt.Println("waiting:", e)
		}
	}
}

func masksAtABadAddress() string {
	const bad = 8
	suspend, change, poll, pselect, epoll := uintptr(130), uintptr(14), uintptr(271), uintptr(270), uintptr(281)
	if runtime.GOARCH == "arm64" {
		suspend, change, poll, pselect, epoll = 133, 135, 73, 72, 22
	}
	mask, sleep := bit(syscall.SIGUSR1), [2]int64{}
	var events [12]byte
	both := [2]uintptr{bad, 8}
	var got []string
	tell := func(call uintptr, a ...uintptr) {
		a = append(a, make([]uintptr, 6)...)
		_, _, e := syscall.Syscall6(call, a[0], a[1], a[2], a[3], a[4], a[5])
		got = append(got, e.Error())
	}
	locked(func() {
		tell(suspend, bad, 8)
		tell(poll, 0, 0, uintptr(unsafe.Pointer(&sleep)), bad, 8)
		tell(pselect, 0, 0, 0, 0, uintptr(unsafe.Pointer(&sleep)), bad)
		tell(pselect, 0, 0, 0, 0, uintptr(unsafe.Pointer(&sleep)), uintptr(unsafe.Pointer(&both)))
		tell(epoll, 0, uintptr(unsafe.Pointer(&events)), 1, 0, bad, 8)
		tell(change, maskCall().block, bad, 0, 8)
		got = append(got, "then "+names(current()))
		tell(change, maskCall().block, uintptr(unsafe.Pointer(&mask)), bad, 8)
		got = append(got, "then "+names(current()))
	})
	return strings.Join(got, ", ")
}

func received(c chan os.Signal) string {
	select {
	case s := <-c:
		return "received " + strconv.Itoa(int(s.(syscall.Signal)))
	case <-time.After(300 * time.Millisecond):
		return "nothing yet"
	}
}

func held(s syscall.Signal) {
	c := make(chan os.Signal, 1)
	signal.Notify(c, s)
	locked(func() {
		block(bit(s))
		kill, self := uintptr(234), syscall.Getpid()
		if runtime.GOARCH == "arm64" {
			kill = 131
		}
		thread := uintptr(186)
		if runtime.GOARCH == "arm64" {
			thread = 178
		}
		id, _, _ := syscall.RawSyscall(thread, 0, 0, 0)
		syscall.RawSyscall(kill, uintptr(self), id, uintptr(s))
		fmt.Println("blocked:", received(c))
		collectWhile(func() {})
		unblock(bit(s))
		fmt.Println("unblocked:", received(c))
	})
}

func output(args ...string) string {
	exe, err := os.Executable()
	if err != nil {
		panic(err)
	}
	out, err := exec.Command(exe, args...).CombinedOutput()
	return strings.ReplaceAll(fmt.Sprintf("%s%v", out, err), "\n", ", ")
}

func main() {
	if len(os.Args) > 1 {
		switch what := os.Args[1]; what {
		case "in main":
			blocks, last := os.Args[2], os.Args[3]
			show("starts with", last)
			child("at start", blocks, last, "", "")
			locked(func() { show("another thread", last) })
			collectWhile(func() {})
		case "every":
			again(every, "PIPE ALRM TSTP CONT TTIN TTOU IO XCPU XFSZ VTALRM WINCH USR1 USR2", "35 63 64")
		case "none":
			again(0, "", "")
		case "three":
			again(bit(syscall.SIGUSR1)|1<<33|1<<63, "USR1", "64")
		case "held":
			s, _ := strconv.Atoi(os.Args[2])
			held(syscall.Signal(s))
		}
		return
	}
	for _, what := range []string{"none", "every", "three"} {
		run(what)
	}
	locked(func() {
		block(every)
		show("blocked", "34 35 63 64")
		collectWhile(func() { time.Sleep(time.Millisecond) })
		child("blocked", "everything", "34 35 63 64", "", "")
		show("still", "34 35 63 64")
		unblock(1<<33 | bit(syscall.SIGUSR2))
		show("less", "35 63 64")
		child("less", "all but USR2", "35 63 64", "", "")
		set(1 << 63)
		show("one", "64")
	})
	locked(func() { show("a new thread", "") })
	waiting(every)
	linux("masks at a bad address", "bad address, bad address, bad address, bad address, bad address, bad address, then , bad address, then USR1", masksAtABadAddress)
	linux("held 10", "blocked: nothing yet, unblocked: received 10, <nil>", func() string { return output("held", "10") })
	linux("held 34", "blocked: nothing yet, signal: signal 34", func() string { return output("held", "34") })
	linux("held 64", "blocked: nothing yet, unblocked: received 64, <nil>", func() string { return output("held", "64") })
	c := make(chan os.Signal, 100)
	signal.Notify(c)
	ignoredAtLaunch = 0
	child("notify of everything", "", "", "", "")
	signal.Stop(c)
	signal.Ignore()
	child("ignore of everything", "", "", ignoredByAll, "35 63 64")
	signal.Reset()
	child("reset of everything", "", "", ignoredByAll, "35 63 64")
	signal.Notify(c, syscall.Signal(34), syscall.Signal(64))
	signal.Ignore(syscall.Signal(34), syscall.Signal(64))
	child("ignore of two", "", "", ignoredByAll, "35 63 64")
	signal.Notify(c)
	child("notify again", "", "", "", "")
	collectWhile(func() {})
	fmt.Println("done")
}

const ignoredByAll = "all but ILL TRAP BUS FPE SEGV SYS PIPE PROF"
