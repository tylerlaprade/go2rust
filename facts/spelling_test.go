package facts

import (
	"strings"
	"testing"

	"golang.org/x/text/unicode/norm"
)

func TestSpellingKeepsNamesApartThatRustMakesOne(t *testing.T) {
	names := []string{
		"K", "\u212a", "KK", "K\u212a", "\u212aK", "\u212a\u212a", "K_", "\u212a_", "K212a_0", "K_212a_0",
		"\u03a9", "\u2126", "\u00c5", "\u212b", "\uac01", "\u1100\u1161\u11a8", "\uac00\u11a8",
		"été", "名前", "x\uf900", "x\u8c48",
		"_", "\u0e33", "\u0eb3", "x\u0e33", "\ufdfa", "\ufdfb", "x\ufdfa", "x_", "\u037a\u212a", "_K", "\u2e2f",
	}
	from := map[string]string{}
	for _, name := range names {
		spelled := Spelling(name)
		if !norm.NFC.IsNormalString(spelled) {
			t.Errorf("Rust changes %+q, the spelling of %+q", spelled, name)
		}
		if norm.NFC.IsNormalString(name) && !strings.ContainsAny(name, "\ufdfa\ufdfb\u037a\u2e2f") && !strings.HasPrefix(name, "\u0e33") && !strings.HasPrefix(name, "\u0eb3") && spelled != name {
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

func TestSpellingReplacesLettersRustRefuses(t *testing.T) {
	for name, want := range map[string]string{
		"\u0e33": "_·e33_0", "x\u0e33": "x\u0e33", "\uff9ea": "_a·ff9e_0", "a\uff9e": "a\uff9e",
		"a\ufdfab": "a_b·fdfa_1", "\u037a\u212a": "_K·37a_0_212a_2", "\u2e2f": "_·2e2f_0",
		"ª": "ª", "ﬁx": "ﬁx", "x٣": "x٣",
	} {
		if got := Spelling(name); got != want {
			t.Errorf("%+q is spelled %+q, not %+q", name, got, want)
		}
	}
}
