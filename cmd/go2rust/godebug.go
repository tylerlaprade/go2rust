package main

import (
	"fmt"
	"go/build"
	"maps"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"

	"golang.org/x/mod/modfile"
	"golang.org/x/tools/go/packages"
)

type linkedSettings struct {
	version string
	chosen  []string
}

const listedSettings = "{{.DefaultGODEBUG}}\n{{with .Module}}{{.GoMod}}{{end}}"

func (t *translator) godebugOf(p *packages.Package) (linkedSettings, error) {
	if !isTestMain(p) {
		command, err := folderBelow(t.srcDir, p)
		if err != nil {
			return linkedSettings{}, err
		}
		return linkedGodebug(t.srcDir, command, t.target, t.build, t.rt)
	}
	for _, tested := range p.Imports {
		if tested.ForTest != "" {
			folder, err := folderBelow(t.srcDir, tested)
			if err != nil {
				return linkedSettings{}, err
			}
			return testGodebug(t.srcDir, folder, p.PkgPath, t.target, t.build, t.rt)
		}
	}
	return linkedSettings{}, fmt.Errorf("%s imports no package that was built for its tests", p.PkgPath)
}

func linkedGodebug(srcDir, command, target string, build buildFlags, rt string) (linkedSettings, error) {
	return settingsIn(srcDir, command, target, build, rt, directivesOfProgram, "-f", listedSettings)
}

func testGodebug(srcDir, folder, program, target string, build buildFlags, rt string) (linkedSettings, error) {
	return settingsIn(srcDir, folder, target, build, rt, directivesOfTests, "-test", "-f", fmt.Sprintf("{{if eq .ImportPath %q}}%s{{end}}", program, listedSettings))
}

type directivesOf func(*build.Package) []build.Directive

func directivesOfProgram(p *build.Package) []build.Directive { return p.Directives }

func directivesOfTests(p *build.Package) []build.Directive {
	return slices.Concat(p.Directives, p.TestDirectives, p.XTestDirectives)
}

func settingsIn(srcDir, command, target string, build buildFlags, rt string, directives directivesOf, listing ...string) (linkedSettings, error) {
	listed, err := askGo(srcDir, target, build, slices.Concat([]string{"list"}, listing, []string{command})...)
	if err != nil {
		return linkedSettings{}, err
	}
	linked, moduleFile, _ := strings.Cut(strings.TrimSuffix(listed, "\n"), "\n")
	if linked == "" {
		return linkedSettings{}, nil
	}
	settings := map[string]string{}
	for setting := range strings.SplitSeq(linked, ",") {
		name, value, _ := strings.Cut(setting, "=")
		settings[name] = value
	}
	environment, err := askGo(srcDir, target, build, "env", "GOMOD", "GOWORK")
	if err != nil {
		return linkedSettings{}, err
	}
	of := strings.Split(environment, "\n")
	changed, err := changedSettings(rt)
	if err != nil {
		return linkedSettings{}, err
	}
	version := declaredVersion(srcDir, command, target, build.tags, moduleFile, of[0], of[1], directives)
	defaults := changed.before(version)
	for name := range defaults {
		if _, ok := settings[name]; !ok {
			version = ""
		}
	}
	if version == "" {
		version, defaults = changed.newest(), nil
	}
	l := linkedSettings{version: version}
	for _, name := range slices.Sorted(maps.Keys(settings)) {
		if value, ok := defaults[name]; !ok || value != settings[name] {
			l.chosen = append(l.chosen, name+"="+settings[name])
		}
	}
	return l, nil
}

func askGo(srcDir, target string, build buildFlags, args ...string) (string, error) {
	cmd := exec.Command("go", args...)
	cmd.Dir = srcDir
	cmd.Env = goEnvironment(target, build)
	var stderr strings.Builder
	cmd.Stderr = &stderr
	out, err := cmd.Output()
	if err != nil {
		return "", fmt.Errorf("go %s: %w\n%s", args[0], err, stderr.String())
	}
	return string(out), nil
}

type changedSetting struct {
	name  string
	minor int
	old   string
}

type settingsChanged []changedSetting

var changedRow = regexp.MustCompile(`(?m)^    \("(\w+)", (\d+), "(\w*)"\),$`)

func changedSettings(rt string) (settingsChanged, error) {
	table, err := os.ReadFile(filepath.Join(rt, "src/godebug/table.rs"))
	if err != nil {
		return nil, err
	}
	var all settingsChanged
	for _, m := range changedRow.FindAllStringSubmatch(string(table), -1) {
		minor, err := strconv.Atoi(m[2])
		if err != nil {
			return nil, err
		}
		all = append(all, changedSetting{m[1], minor, m[3]})
	}
	return all, nil
}

func (all settingsChanged) newest() string {
	minor := 0
	for _, setting := range all {
		minor = max(minor, setting.minor)
	}
	return fmt.Sprintf("1.%d", minor)
}

func (all settingsChanged) before(version string) map[string]string {
	defaults := map[string]string{}
	minor, err := strconv.Atoi(strings.TrimPrefix(version, "1."))
	if err != nil {
		return defaults
	}
	for _, setting := range all {
		if minor < setting.minor {
			defaults[setting.name] = setting.old
		}
	}
	return defaults
}

var withMinor = regexp.MustCompile(`^(?:go)?(1\.\d+)(?:\..*)?$`)

func minorVersion(version string) string {
	if m := withMinor.FindStringSubmatch(version); m != nil {
		return m[1]
	}
	return ""
}

func declaredVersion(srcDir, command, target string, tags []string, moduleFile, mainModule, workspace string, directives directivesOf) string {
	version := ""
	var godebug []*modfile.Godebug
	switch {
	case workspace != "" && workspace != "off":
		text, err := os.ReadFile(workspace)
		if err != nil {
			return ""
		}
		work, err := modfile.ParseWork(workspace, text, nil)
		if err != nil {
			return ""
		}
		version, godebug = "1.18", work.Godebug
		if work.Go != nil {
			version = work.Go.Version
		}
	case moduleFile != "":
		if !filepath.IsAbs(moduleFile) {
			moduleFile = filepath.Join(srcDir, moduleFile)
		}
		text, err := os.ReadFile(moduleFile)
		if err != nil {
			return ""
		}
		module, err := modfile.Parse(moduleFile, text, nil)
		if err != nil {
			return ""
		}
		version, godebug = "1.16", module.Godebug
		if module.Go != nil {
			version = module.Go.Version
		}
	case mainModule == "":
		version = "1.20"
	}
	for _, setting := range godebug {
		if setting.Key == "default" {
			version = setting.Value
		}
	}
	context := build.Default
	context.GOOS, context.GOARCH, _ = strings.Cut(target, "/")
	context.CgoEnabled = false
	context.BuildTags = tags
	p, err := context.ImportDir(filepath.Join(srcDir, command), 0)
	if err != nil {
		return ""
	}
	for _, directive := range directives(p) {
		if setting, ok := strings.CutPrefix(directive.Text, "//go:debug"); ok {
			if name, value, _ := strings.Cut(strings.TrimSpace(setting), "="); name == "default" {
				version = value
			}
		}
	}
	return minorVersion(version)
}
