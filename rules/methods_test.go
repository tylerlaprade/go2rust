package rules

import (
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func TestClashingMethodNamesAreTheRuntimes(t *testing.T) {
	std := []string{"clone", "into", "try_into"}
	for _, check := range []struct {
		function string
		blocks   string
	}{
		{"isMethodOfPtr", `impl<T(?:: [^{]*?)?> (?:Place for )?(?:crate::mem::)?Ptr<T>`},
		{"isMethodOfIface", `(?:impl (?:crate::iface::)?(?:Iface|NonEmpty)|pub trait GoInterface)`},
	} {
		want := slices.Clone(std)
		files, err := filepath.Glob("../rt/src/*.rs")
		if err != nil {
			t.Fatal(err)
		}
		for _, file := range files {
			text, err := os.ReadFile(file)
			if err != nil {
				t.Fatal(err)
			}
			for _, block := range regexp.MustCompile(`(?ms)^`+check.blocks+` \{\n(.*?)^\}`).FindAllStringSubmatch(string(text), -1) {
				for _, method := range regexp.MustCompile(`(?m)^    (?:pub )?(?:const )?(?:unsafe )?fn (\w+)(?:<.*?>)?\((?:&?(?:mut )?self)\b`).FindAllStringSubmatch(block[1], -1) {
					want = append(want, method[1])
				}
			}
		}
		slices.Sort(want)
		want = slices.Compact(want)
		got := caseNames(t, check.function)
		slices.Sort(got)
		if !slices.Equal(got, want) {
			t.Errorf("%s is not what the runtime calls with a dot:\n is   %s\n want %s", check.function, strings.Join(got, " "), strings.Join(want, " "))
		}
	}
}
