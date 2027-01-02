package widest

import "fmt"

func Texts() []string {
	return []string{fmt.Sprintf("%.65535f", 1.5), fmt.Sprintf("%.65535e", 0.1), fmt.Sprintf("%65535d", 7), fmt.Sprintf("%.65535d", 7)}
}
