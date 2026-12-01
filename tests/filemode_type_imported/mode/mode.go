package mode

import sys "os"

func IsLink(bits uint32) bool {
	return sys.FileMode(bits).Type() == sys.ModeSymlink
}
