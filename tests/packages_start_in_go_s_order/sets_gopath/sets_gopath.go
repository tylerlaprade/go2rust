package sets_gopath

import (
	"main/starts"
	"os"
)

var Started = starts.Add("sets_gopath")

func init() {
	os.Setenv("GOPATH", "set by a package that go/build does not know")
}
