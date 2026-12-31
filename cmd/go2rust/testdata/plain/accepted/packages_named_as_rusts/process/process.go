package process

import (
	"example.org/p_packages_named_as_rusts/env"
	"os"
)

func Stop(n int) {
	if env.Words(n) > 4 {
		os.Exit(n)
	}
}
