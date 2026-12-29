package facts

import (
	"fmt"
	"strings"
	"unicode"
	"unicode/utf8"

	"golang.org/x/text/unicode/norm"
)

const SpellingMark = "·"

func Spelling(name string) string {
	if strings.IndexFunc(name, func(r rune) bool { return r >= utf8.RuneSelf }) < 0 {
		return name
	}
	var spelled strings.Builder
	var original []string
	for at := 0; at < len(name); {
		end := at + norm.NFC.NextBoundaryInString(name[at:], true)
		letters, before := name[at:end], spelled.Len()
		for i, r := range norm.NFC.String(letters) {
			if !rustTakes(r, at+i == 0) {
				r = '_'
			}
			spelled.WriteRune(r)
		}
		if spelled.String()[before:] != letters {
			for i, r := range letters {
				original = append(original, fmt.Sprintf("%x_%d", r, at+i))
			}
		}
		at = end
	}
	if original == nil {
		return name
	}
	return spelled.String() + SpellingMark + strings.Join(original, "_")
}

func rustTakes(r rune, first bool) bool {
	if unicode.Is(unicode.Pattern_Syntax, r) {
		return false
	}
	for i, part := range norm.NFKC.String(string(r)) {
		starts := part == '_' || unicode.In(part, startsName...)
		if !starts && (first && i == 0 || !unicode.In(part, continuesName...)) {
			return false
		}
	}
	return true
}

var (
	startsName    = []*unicode.RangeTable{unicode.L, unicode.Nl, unicode.Other_ID_Start}
	continuesName = []*unicode.RangeTable{unicode.Mn, unicode.Mc, unicode.Nd, unicode.Pc, unicode.Other_ID_Continue}
)
