package rt

import "embed"

//go:embed Cargo.toml build.rs third-party-notices.txt .cargo/config.toml adapters hooks src triplets
//go:embed lines/Cargo.toml lines/lib.rs
//go:embed positions/*.toml positions/*.rs positions/linker
//go:embed tests/runtime.rs tests/windows
var Source embed.FS
