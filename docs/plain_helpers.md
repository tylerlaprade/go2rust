# What go2rust adds to a plain program

Look in the package's `helpers.rs` for the functions its Go code needs. A package that needs none has no such file. Methods on a program's own types stay with those types. The module name can gain underscores to avoid a name the program uses.

The tables count lines from `fn` through its closing brace in the Rust that the translator writes before rustfmt. The counts include blank lines within a function and exclude surrounding types, imports, attributes and `impl` blocks. Counts on the same line follow the names in order. Different forms of one function depend on what the program uses.

Each source file below is in [plain](../plain). The functions are go2rust implementations of the behavior described here. Two follow Go's implementation closely enough that [the output includes Go's notice](../cmd/go2rust/plain.go).

| Function | Lines | Source and reason for the Go notice |
| --- | ---: | --- |
| `grown_capacity` | 18 | `slice_helpers.go` follows Go's `runtime.nextslicecap` and allocator size classes. A later `cap`, reslice or append can reveal how much room an append left. |
| `random_f32` | 8 | `draw.go` follows the rounding and retry in Go's `math/rand.Rand.Float32`. A fraction that rounds up to 1 must be drawn again. |

## IP networks

| Source | Function | Lines | What the Go program can observe |
| --- | --- | ---: | --- |
| `network.go` | `Network::parse` | 16 | A prefix selects the network bits. A zone or a sign in the prefix is invalid. Leading zeros are valid in a prefix and invalid in an IPv4 octet. |
| `network.go` | `Network::contains`, `Network::fmt` | 9, 6 | An IPv4 address mapped into IPv6 can match an IPv4 network. The masked address determines which prefix length to print. |
| `network.go` | `Network::mask_hex` | 6 | A mask keeps all its bytes, even when the network prints as IPv4. |

## Files and input

| Source | Function | Lines | What the Go program can observe |
| --- | --- | ---: | --- |
| `files.go` | `open_file` | 12 or 17 | Windows permits opening a directory and restricts sharing. The longer form reports the operation, path and reason. |
| `files.go` | `create_file` | 8 or 21 | Creation opens for reading and writing and truncates an existing file. The longer form distinguishes Windows directory errors. |
| `files.go` | `scan_lines` | 18 | A scanner strips LF and a preceding CR, accepts a final unterminated line and stops at its token limit. |
| `files.go` | `scan_lines`, `ScanLines::next` | 8, 19 | When the program checks `Scanner.Err`, the iterator keeps the read error or reports an overlong token. |
| `stdin.go` | `standard_input` | 36 | File and pipe reads leave unread bytes for the next consumer. This includes 13 lines for `Input::read`, which retries a would-block error and uses the console reader on Windows. |
| `stdin.go` | `read_all` | 5 or 6 | The program checks the read before using the bytes. When it prints the error, the message names /dev/stdin. |
| `stdin.go` | `read_byte` | 7 | A failed single-byte read leaves the destination unchanged. |
| `line_reader.go` | `LineReader::read_line` | 20 | A buffered reader keeps the delimiter and saves any bytes read beyond it for the next call. |
| `scan.go` | `scan_result` | 6 | A failed scan still returns the number of arguments it filled. |
| `reader.go` | `split_after` | 4 | Splitting after a separator keeps the last empty piece. |
| `reader.go`, `file_bytes.go` | `write_bytes`, `write_error` | 10 each | Go strings can contain arbitrary bytes. The Windows console needs replacement characters. Standard output also gets a flush. |
| `line_text.go` | `trim_space` | 11 | Trimming whitespace leaves invalid bytes in the line untouched. |
| `file_writer.go` | `writer`, `Writer::result` | 3, 3 | The buffer holds 4,096 bytes and remembers the first write error. |
| `file_writer.go` | `Writer::write`, `write_all`, `flush` | 3, 12, 8 | A full buffer can remain unwritten until the next write or an explicit flush. |
| `file_writer.go` | `Writer::drop` | 3 | Only a deferred flush makes the writer flush at scope exit. |

## Paths and system calls

| Source | Function | Lines | What the Go program can observe |
| --- | --- | ---: | --- |
| `environment.go` | `getenv` | 6 | An absent variable or invalid name gives an empty value. |
| `environment.go` | `lstat` | 13 | A trailing separator affects which file Windows checks. |
| `environment.go` | `create_folder` | 4 Unix, 3 Windows | Unix takes permission bits when making a directory. Windows ignores the mode. |
| `environment.go` | `create_folders` | 34 | Missing parents are made first. The error names the directory that failed. |
| `environment.go` | `write_file` | 21 or 36 | The mode applies on creation. The longer form distinguishes opening from writing and includes the path. |
| `environment.go` | `to_letters`, `from_letters`, `folder_of` | 14, 8, 3 | Directory operations preserve Unix bytes or Windows code units even when the name isn't valid text. |
| `path_text.go` | `volume`, `clean` | 29, 54 | Cleaning a path respects Windows volumes and network shares, roots, separators, dots and parent directories. |
| `path_text.go` | `folder`, `join` | 11, 17 | Go cleans the directory or joined path. Joining handles empty parts and Windows drives. |
| `paths.go` | `dir`, `executable` | 12, 41 | A program can find its directory, including when Linux reports a deleted executable or macOS resolves a relative invocation. |
| `file_changes.go` | `remove` | 11 | The same call removes a file or an empty directory and returns the appropriate error. |
| `file_changes.go` | `file_error` | 3 or 4 | The operation and original path precede the reason, as text or bytes. |
| `system.go` | `message` | 10 or 12 | The system message loses Rust's numeric suffix. Unix capitalization differs. Paths made from text can also contain a zero byte. |

## Errors, logging and control flow

| Source | Function | Lines | What the Go program can observe |
| --- | --- | ---: | --- |
| `error_helpers.go` | `Context::fmt`, `Context::source`, `wrap` | 3, 3, 7 | A wrapped error has a message of its own and keeps its cause. |
| `error_helpers.go` | `is_failure`, `same_failure`, `describe` | 8, 7, 3 | `errors.Is` follows causes and handles nil. Printing a nil error gives `<nil>`. |
| `error_helpers.go` | `atoi` | 16 or 15 | Conversion distinguishes bad syntax and overflow. The pair keeps the value on error. The other form returns a boxed error. |
| `failures.go` | `invalid_syntax`, `out_of_range`, each named error of the program | 4 each | Repeated reads of one error must refer to the same object. |
| `log.go` | `log`, `log_message`, `log_bytes` | 4, 3, 5 or 7 | The prefix, optional date and time, and message go to standard error with a final newline. A message can already end in a newline or contain arbitrary bytes. |
| `defer.go` | `defer`, `Deferred::drop` | 3, 3 | Calls saved for function exit run in reverse order, including during unwinding. |
| `goroutines.go` | `go` | 11 | A panic in a worker must stop the program after that worker unwinds. |
| `time.go` | `sleep_nanos` | 5 | A negative duration returns immediately. |
| `secure_draw.go` | `random_below` | 13 | For `crypto/rand.Int` with a positive `int64` limit, draw from the system and reject values outside the range so each result is equally likely. A limit of one gives zero without a draw. |
| `draw.go` | `entries` | 5 | A loop that picks an entry needs a fresh starting point each time, even if the map never changes. |

## Lists and records

| Source | Function | Lines | What the Go program can observe |
| --- | --- | ---: | --- |
| `slice_helpers.go` | `IntSlice::new`, `from`, `deref` | 5, 3, 3 | A slice made with spare capacity or from a literal exposes only its current elements. Copies share those elements. |
| `slice_helpers.go` | `capacity`, `view`, `append` | 3, 4, 15 | A view can extend up to its capacity. An append that fits changes the same storage. |
| `slice_helpers.go` | `pointer`, `Element::eq`, `Element::deref` | 4, 3, 3 | An element pointer keeps the original allocation and index when the slice grows. |
| `record.go` | `clone`, `replace` | 4 + fields, 2 + fields | A copy gets separate fields. Assigning a whole record preserves pointers into the destination. |
| `shared.go` | field getter, `replace` | 3 each getter, 2 + fields written | A field read releases its borrow before the next operation. A whole-record write reaches existing holders. |
| `absent.go` | `drop` | 6 or 8 | The last owner unlinks a chain or several branches without a recursive call for each record. |
| `owned_maps_write.go` | `drop` | 4 + twice the number of child maps | A tree stored in maps can also be deeper than the thread stack. |

The separate crates `chrono`, `fastrand`, `getrandom` and [`go_input`](../go_input/README.md) supply local time, ordinary random draws, secure random draws and typed input. Their source isn't written into the program.
