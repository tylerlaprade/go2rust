package refuse

import (
	"os"
	"syscall"
)

const processesOfTheUser = 6

func Possible() bool { return os.Getuid() != 0 }

func Threads() {
	if err := syscall.Setrlimit(processesOfTheUser, &syscall.Rlimit{Cur: 1, Max: 1}); err != nil {
		panic(err)
	}
}
