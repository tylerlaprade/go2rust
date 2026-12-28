package slash

import "runtime"

type Named struct{ Line int }

func Here() Named {
	_, _, line, _ := runtime.Caller(0)
	return Named{line}
}
