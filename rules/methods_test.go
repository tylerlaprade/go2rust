package rules

import (
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func methodsPointersTakeFromThePrelude(t *testing.T) []string {
	t.Helper()
	files, err := filepath.Glob("../rt/src/*.rs")
	if err != nil {
		t.Fatal(err)
	}
	var texts []string
	for _, file := range files {
		text, err := os.ReadFile(file)
		if err != nil {
			t.Fatal(err)
		}
		texts = append(texts, string(text))
	}
	runtime := strings.Join(texts, "\n")
	prelude := regexp.MustCompile(`(?ms)^pub mod prelude \{\n(.*?)^\}`).FindString(runtime)
	var traits, methods []string
	for _, trait := range regexp.MustCompile(`(?ms)^pub trait (\w+)[^{]*\{\n(.*?)^\}`).FindAllStringSubmatch(runtime, -1) {
		name, body := trait[1], trait[2]
		imported := regexp.MustCompile(`\b` + name + `\b`).MatchString(prelude)
		ofPointers := regexp.MustCompile(`(?m)^impl<[^\n]*> (?:\w+::)*` + name + ` for (?:Ptr<|[A-Z]\b)`).MatchString(runtime)
		if !imported || !ofPointers {
			continue
		}
		traits = append(traits, name)
		for _, method := range regexp.MustCompile(`(?m)^    fn (\w+)(?:<.*?>)?\((?:mut )?self\b`).FindAllStringSubmatch(body, -1) {
			methods = append(methods, method[1])
		}
	}
	for _, name := range []string{"GoType", "GoUnder", "Of", "Place", "Zero"} {
		if !slices.Contains(traits, name) {
			t.Errorf("%s is in the prelude and every pointer has it, and only %q were found", name, traits)
		}
	}
	return methods
}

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
		if check.function == "isMethodOfPtr" {
			want = append(want, methodsPointersTakeFromThePrelude(t)...)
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
