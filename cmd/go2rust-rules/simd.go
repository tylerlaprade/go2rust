package main

import (
	"fmt"
	"maps"
	"os"
	"os/exec"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"
)

const withoutSIMD = "nosimdstable"

func turnOffSIMD(srcDir, experiments string) error {
	names := strings.FieldsFunc(experiments, func(r rune) bool { return r == ',' })
	if slices.Contains(names, withoutSIMD) || slices.Contains(names, "simdstable") {
		return nil
	}
	off := strings.Join(append(names, withoutSIMD), ",")
	accepts := exec.Command("go", "env", "GOEXPERIMENT")
	accepts.Dir = srcDir
	accepts.Env = append(os.Environ(), "GOEXPERIMENT="+off)
	if accepts.Run() != nil {
		return nil
	}
	return os.Setenv("GOEXPERIMENT", off)
}

func refuseSIMD(roots []*packages.Package) error {
	route := routeToSIMD(roots, func(p *packages.Package) bool { return p.Module != nil })
	if route == nil {
		route = routeToSIMD(roots, func(*packages.Package) bool { return true })
	}
	if route == nil {
		return nil
	}
	return fmt.Errorf("go2rust does not translate Go's simd packages yet: %s", strings.Join(route, " imports "))
}

func routeToSIMD(roots []*packages.Package, through func(*packages.Package) bool) []string {
	off := slices.Contains(strings.Split(os.Getenv("GOEXPERIMENT"), ","), withoutSIMD)
	seen := map[*packages.Package]bool{}
	var routes [][]*packages.Package
	for _, root := range roots {
		routes = append(routes, []*packages.Package{root})
	}
	for len(routes) > 0 {
		route := routes[0]
		routes = routes[1:]
		last := route[len(route)-1]
		if seen[last] {
			continue
		}
		seen[last] = true
		if isSIMD(last) && (off || len(last.GoFiles) > 0) {
			var names []string
			for _, p := range route {
				names = append(names, p.PkgPath)
			}
			return names
		}
		if !through(last) {
			continue
		}
		for _, path := range slices.Sorted(maps.Keys(last.Imports)) {
			routes = append(routes, append(slices.Clone(route), last.Imports[path]))
		}
	}
	return nil
}

func isSIMD(p *packages.Package) bool {
	return p.Module == nil && (p.PkgPath == "simd" || strings.HasPrefix(p.PkgPath, "simd/"))
}
