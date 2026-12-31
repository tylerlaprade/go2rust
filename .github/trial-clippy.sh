set -u
INPUT="patch.crates-io.go_input.path=\"$PWD/go_input\""
C=$RUNNER_TEMP/rows; mkdir -p $C
go build -o $RUNNER_TEMP/go2rust ./cmd/go2rust || exit 1
row() {
  mkdir -p $C/$1/go && cd $C/$1/go || exit 1
  git init -q && git fetch -q --depth 1 https://github.com/$2 $3 && git checkout -q FETCH_HEAD || exit 1
  rm -rf .cargo
  [ -f go.mod ] || go mod init "example.org/${2##*/}"
  $RUNNER_TEMP/go2rust -force . ../rust || { echo "ROW $1 REFUSED"; return; }
  cd ../rust; rm -rf .cargo; command cat Cargo.toml
  for kind in build clippy; do
    echo "=== ROW $1 cargo $kind"; if grep -q "^go_input" Cargo.toml; then cargo $kind --config "$INPUT"; else cargo $kind; fi 2>&1 | tee ../$kind.txt; echo "exit ${PIPESTATUS[0]}"; touch src/*.rs
  done
  rm -rf target
}
row 25 MichaelGame-Dev/steam_utm_generator aeaccc86739149fc7428c0013b6a9fa68e6fe938
row 13 Bana0615/GoSlots a5628636cfc212ee1e771c738fb38f295251cfad
row 3 AScotM/edi_visualizer b36d5c3ee517acf04c519445b65da670d002283c
