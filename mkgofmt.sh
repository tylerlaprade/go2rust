d=$1; mkdir -p $d/internal/diff; root=$(go env GOROOT)
for f in gofmt internal rewrite simplify; do grep -v 'counter' $root/src/cmd/gofmt/$f.go | sed 's|"internal/diff"|"gofmt/internal/diff"|' > $d/$f.go; done
cp $root/src/internal/diff/diff.go $d/internal/diff/
printf 'module gofmt\n\ngo 1.27\n\nrequire golang.org/x/sync v0.25.0\n' > $d/go.mod
grep 'golang.org/x/sync v0.25.0' go.sum > $d/go.sum
(cd $d && go build -o ./gofmt-go .)
