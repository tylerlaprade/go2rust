package facts

import (
	"testing"

	"golang.org/x/text/unicode/norm"
)

func TestSpellingKeepsNamesApartThatRustMakesOne(t *testing.T) {
	names := []string{
		"K", "\u212a", "KK", "K\u212a", "\u212aK", "\u212a\u212a", "K_", "\u212a_", "K212a_0", "K_212a_0",
		"\u03a9", "\u2126", "\u00c5", "\u212b", "\uac01", "\u1100\u1161\u11a8", "\uac00\u11a8",
		"été", "名前", "x\uf900", "x\u8c48",
	}
	from := map[string]string{}
	for _, name := range names {
		spelled := Spelling(name)
		if !norm.NFC.IsNormalString(spelled) {
			t.Errorf("Rust changes %+q, the spelling of %+q", spelled, name)
		}
		if norm.NFC.IsNormalString(name) && spelled != name {
			t.Errorf("%+q is spelled %+q, and Rust would have kept it", name, spelled)
		}
		if other, ok := from[spelled]; ok {
			t.Errorf("%+q and %+q are both spelled %+q", other, name, spelled)
		}
		if again := Spelling(spelled); again != spelled {
			t.Errorf("%+q is spelled %+q the second time", spelled, again)
		}
		from[spelled] = name
	}
}
