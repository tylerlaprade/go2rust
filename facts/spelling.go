package facts

import (
	"fmt"
	"strings"

	"golang.org/x/text/unicode/norm"
)

const SpellingMark = "·"

func Spelling(name string) string {
	if norm.NFC.IsNormalString(name) {
		return name
	}
	var original []string
	for at := 0; at < len(name); {
		end := at + norm.NFC.NextBoundaryInString(name[at:], true)
		if letters := name[at:end]; !norm.NFC.IsNormalString(letters) {
			for i, r := range letters {
				original = append(original, fmt.Sprintf("%x_%d", r, at+i))
			}
		}
		at = end
	}
	return norm.NFC.String(name) + SpellingMark + strings.Join(original, "_")
}
