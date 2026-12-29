package rt

import "embed"

//go:embed Cargo.toml build.rs build_lines.rs third-party-notices.txt .cargo/config.toml adapters src triplets
//go:embed lines/Cargo.toml lines/lib.rs
//go:embed positions/*.toml positions/*.rs positions/linker
var Source embed.FS

//go:embed without_lines
var WithoutLines embed.FS
