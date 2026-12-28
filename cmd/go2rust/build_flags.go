package main

import (
	"fmt"
	"os/exec"
	"regexp"
	"slices"
	"strings"
)

var translationTags = []string{"purego"}

type buildFlags struct {
	tags    []string
	modules []string
}

func (b buildFlags) String() string {
	return strings.Join(append([]string{"-tags=" + strings.Join(b.tags, ",")}, b.modules...), " ")
}

func (b buildFlags) arguments() []string {
	arguments := []string{"-tags=" + strings.Join(b.tags, ",")}
	for _, flag := range b.modules {
		arguments = append(arguments, strings.Trim(flag, `'"`))
	}
	return arguments
}

func (b buildFlags) with(tag string) buildFlags {
	if slices.Contains(b.tags, tag) {
		return b
	}
	return buildFlags{tags: append(slices.Clone(b.tags), tag), modules: b.modules}
}

func buildFlagsIn(srcDir string) (buildFlags, error) {
	cmd := exec.Command("go", "env", "GOFLAGS")
	cmd.Dir = srcDir
	out, err := cmd.Output()
	if err != nil {
		return buildFlags{}, fmt.Errorf("%s: %w", strings.Join(cmd.Args, " "), err)
	}
	return parseBuildFlags(string(out)), nil
}

var goFlag = regexp.MustCompile(`'[^']*'|"[^"]*"|\S+`)

func parseBuildFlags(goflags string) buildFlags {
	var tags string
	var modules []string
	for _, flag := range goFlag.FindAllString(goflags, -1) {
		name, value, _ := strings.Cut(strings.Trim(flag, `'"`), "=")
		switch strings.TrimLeft(name, "-") {
		case "tags":
			tags = value
		case "mod", "modfile":
			modules = append(modules, flag)
		}
	}
	added := strings.FieldsFunc(tags, func(r rune) bool { return strings.ContainsRune(`, '"`, r) })
	slices.Sort(added)
	added = slices.DeleteFunc(slices.Compact(added), func(tag string) bool { return slices.Contains(translationTags, tag) })
	return buildFlags{tags: slices.Concat(translationTags, added), modules: modules}
}
