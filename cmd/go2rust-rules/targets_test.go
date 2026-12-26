package main

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestCfgNamesExactlyTheTargets(t *testing.T) {
	for _, c := range []struct{ on, want string }{
		{"darwin/amd64 darwin/arm64 linux/amd64 linux/arm64", ""},
		{"darwin/amd64 darwin/arm64", `target_os = "macos"`},
		{"darwin/arm64 linux/arm64", `target_arch = "aarch64"`},
		{"linux/amd64", `all(target_os = "linux", target_arch = "x86_64")`},
		{"darwin/amd64 darwin/arm64 linux/arm64", `any(target_os = "macos", target_arch = "aarch64")`},
		{"darwin/amd64 linux/arm64", `any(all(target_os = "macos", target_arch = "x86_64"), all(target_os = "linux", target_arch = "aarch64"))`},
	} {
		if got := cfgFor(strings.Fields(c.on), everyTarget); got != c.want {
			t.Errorf("cfgFor(%s) = %s, want %s", c.on, got, c.want)
		}
	}
}

func TestMergeMarksOnlyWhatDiffers(t *testing.T) {
	mac := "use a;\nconst N: i32 = 1;\n/// f's doc.\n#[inline]\nfn f() {\n    g();\n}\nfn mac() {}\n"
	linux := "use a;\nconst N: i32 = 2;\n/// f's doc.\n#[inline]\nfn f() {\n    g();\n}\n"
	want := "use a;\n#[cfg(target_os = \"macos\")]\nconst N: i32 = 1;\n#[cfg(target_os = \"linux\")]\nconst N: i32 = 2;\n/// f's doc.\n#[inline]\nfn f() {\n    g();\n}\n#[cfg(target_os = \"macos\")]\nfn mac() {}\n"
	got := mergeTexts([]string{mac, linux}, []string{"darwin/arm64", "linux/arm64"}, items)
	if got != want {
		t.Errorf("merged:\n%s\nwant:\n%s", got, want)
	}
}

func TestAListIsSplitOnlyWhereEveryTargetHasIt(t *testing.T) {
	targets := []string{"darwin/arm64", "linux/arm64"}
	mac, linux := "\nlist![\n    a,\n];\n", "\nlist![\n    a,\n    b,\n];\n"
	mac, linux = strings.ReplaceAll(mac, "list!", "gort::type_lists!"), strings.ReplaceAll(linux, "list!", "gort::type_lists!")
	merge := func(texts ...string) string { return mergeTexts(texts, targets, rootItemsOf(texts)) }
	if got, want := merge(mac, linux), "\ngort::type_lists![\n    a,\n#[cfg(target_os = \"linux\")]\n    b,\n];\n"; got != want {
		t.Errorf("both have it:\n%s\nwant:\n%s", got, want)
	}
	if got, want := merge("\n", linux), "\n#[cfg(target_os = \"linux\")]\ngort::type_lists![\n    a,\n    b,\n];\n"; got != want {
		t.Errorf("only Linux has it:\n%s\nwant:\n%s", got, want)
	}
}

func TestEachTargetKeepsItsOrder(t *testing.T) {
	versions := [][]string{{"a\n", "b\n", "c\n"}, {"b\n", "a\n", "c\n"}, {"c\n", "a\n"}}
	targets := []string{"darwin/arm64", "linux/amd64", "linux/arm64"}
	var merged []mergedItem
	for i, v := range versions {
		merged = alignItems(merged, v, targets[i])
	}
	for i, v := range versions {
		var got []string
		for _, item := range merged {
			for _, on := range item.on {
				if on == targets[i] {
					got = append(got, item.text)
				}
			}
		}
		if strings.Join(got, "") != strings.Join(v, "") {
			t.Errorf("%s runs %q, want %q", targets[i], got, v)
		}
	}
}

func TestItemsEndWhereRustsDo(t *testing.T) {
	want := []string{
		"/// A doc with a { brace.\n#[repr(C)]\nstruct S {\na: u8,\n}\n",
		"fn f() {\nlet s = \"}\\\"{\";\nlet c = '}';\nlet l: &'static str = s;\n/* } */\n}\n",
		"go_struct!(S { a });\n",
		"\n",
		"#[cfg(x)]\nconst N: [u8; 2] = [\n1,\n2,\n];\n",
	}
	got := items(strings.Join(want, ""))
	for i, item := range want {
		if i >= len(got) || strings.TrimSpace(got[i]) != strings.TrimSpace(item) {
			t.Errorf("item %d of %q, want %q", i, got, item)
		}
	}
}

func TestSharedCratesDoNotDependOnTheProgram(t *testing.T) {
	const imports = "package main\n\nimport \"net\"\n\nvar listen = net.Listen\n"
	crates := func(fileName string) map[string]string {
		dir := t.TempDir()
		for name, text := range map[string]string{
			"src/go.mod":      "module program\n\ngo 1.24\n",
			"src/main.go":     "package main\n\nfunc main() {}\n",
			"src/" + fileName: imports,
		} {
			path := filepath.Join(dir, name)
			if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
				t.Fatal(err)
			}
		}
		if err := run(filepath.Join(dir, "src"), filepath.Join(dir, "out"), "", filepath.Join(dir, "cache"), everyTarget); err != nil {
			t.Fatal(err)
		}
		texts := map[string]string{}
		root := filepath.Join(dir, "cache", goVersion())
		for _, crate := range []string{"go_syscall", "go_net"} {
			files, _ := filepath.Glob(filepath.Join(root, crate, "*.*"))
			if len(files) < 3 {
				t.Fatalf("%s has only %d files", crate, len(files))
			}
			for _, f := range files {
				b, err := os.ReadFile(f)
				if err != nil {
					t.Fatal(err)
				}
				texts[filepath.Join(crate, filepath.Base(f))] = string(b)
			}
		}
		return texts
	}
	linux, every := crates("net_linux.go"), crates("net.go")
	for name := range every {
		if linux[name] != every[name] {
			t.Errorf("%s differs when a program imports it on Linux only", name)
		}
	}
}

func TestACommentAloneGetsNoCfg(t *testing.T) {
	mac := "// About both.\n\n// About a and b.\n\n/// a's doc.\nfn a() {}\n// The end.\n"
	linux := "// About both.\n\n/// a's doc.\nfn a() {}\n"
	want := "// About both.\n\n// About a and b.\n\n/// a's doc.\nfn a() {}\n// The end.\n"
	got := mergeTexts([]string{mac, linux}, []string{"darwin/arm64", "linux/arm64"}, items)
	if got != want {
		t.Errorf("merged:\n%s\nwant:\n%s", got, want)
	}
}

func TestACommentAboveAnItemTravelsWithIt(t *testing.T) {
	mac := "// Why n.\nconst N: i32 = 1;\n"
	linux := "// Why n.\nconst N: i32 = 2;\n"
	want := "#[cfg(target_os = \"macos\")]\n// Why n.\nconst N: i32 = 1;\n#[cfg(target_os = \"linux\")]\n// Why n.\nconst N: i32 = 2;\n"
	got := mergeTexts([]string{mac, linux}, []string{"darwin/arm64", "linux/arm64"}, items)
	if got != want {
		t.Errorf("merged:\n%s\nwant:\n%s", got, want)
	}
}

func TestACrateWithATextForEachTargetIsRefused(t *testing.T) {
	dir := t.TempDir()
	targets := []string{"linux/amd64", "darwin/arm64"}
	text := func(method string) *crate {
		return &crate{name: "go_shape_1", rootFile: "lib.rs", native: method, manifest: "[package]\n"}
	}
	err := writeCrate(dir, dir, []*crate{text("Outer::Name"), text("Inner::Name")}, targets, formatterProgram{version: "none"}, nil)
	if err == nil || !strings.Contains(err.Error(), "linux/amd64") || !strings.Contains(err.Error(), "darwin/arm64") {
		t.Errorf("two texts for one crate give the error %v", err)
	}
	if err := writeCrate(dir, dir, []*crate{text("Outer::Name"), text("Outer::Name")}, targets, formatterProgram{version: "none"}, nil); err != nil {
		t.Error(err)
	}
}
