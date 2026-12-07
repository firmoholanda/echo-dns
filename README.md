# 🔊 echo-dns

![rust](https://img.shields.io/badge/rust-2024_edition-dea584?logo=rust&logoColor=white)
![milestone](https://img.shields.io/badge/milestone-1_of_5-8a2be2)
![deps](https://img.shields.io/badge/dependencies-0-2ea44f)

a tiny ad-blocking dns server, built one milestone at a time to learn rust.
a query goes out, an echo comes back.

## 🗺️ milestones

| | milestone | you'll learn |
|---|---|---|
| 🟣 | **1. parse a dns packet** ← you are here | structs, enums, slices, `Result` + `?`, lifetimes |
| ⚪ | 2. udp forwarder on port 53 | `std::net::UdpSocket`, error handling |
| ⚪ | 3. blocklist (`0.0.0.0` for ad domains) | `HashSet`, file io, ownership of strings |
| ⚪ | 4. async with `tokio` + ttl cache | async/await, `Arc<Mutex<…>>`, `Send`/`Sync` |
| ⚪ | 5. cli, logging, stats endpoint | `clap`, `tracing`, integration tests |

## 🚀 getting started

```sh
cargo test              # 14 red tests, 2 ignored stretch tests
cargo test read_u8      # run just one exercise
cargo test -- --include-ignored   # include the stretch tests
```

open `src/packet.rs` and replace each `todo!()`. the tests in `tests/packet_tests.rs` go in the same order.
when everything is green, delete the `#![allow(...)]` line at the top of `packet.rs`.

## 💡 hints (only read when stuck)

<details><summary>🔹 exercise 1: <code>read_u8</code></summary>

`self.buf.get(i)` returns an `Option<&u8>` instead of panicking. turn it into a `Result` with `.ok_or(...)`, then use `?`.
</details>

<details><summary>🔹 exercise 2: <code>read_u16</code></summary>

you can get two bytes at once with `self.buf.get(self.pos..self.pos + 2)`. then look at `u16::from_be_bytes`.
check the test: the error should say `needed: 2`, not 1.
</details>

<details><summary>🔹 exercise 3: <code>read_name</code></summary>

loop: read a length byte. `0` means you're done. `64..=191` is invalid. otherwise read that many bytes as one label.
collect labels into a `Vec<String>` and `.join(".")`. `String::from_utf8_lossy` turns bytes into text.
</details>

<details><summary>🔹 exercise 4: <code>Header::parse</code></summary>

six `reader.read_u16()?` calls inside a struct literal. struct fields are evaluated in the order you write them.
</details>

<details><summary>🔹 exercise 5: flag bits</summary>

a bitwise and: `self.flags & 0x8000 != 0`. which mask is bit 8?
</details>

<details><summary>🔹 exercise 6: <code>Question</code> + <code>Packet</code></summary>

`QueryType` already implements `From<u16>`, so `reader.read_u16()?.into()` works.
for the questions: a `for` loop with `Vec::push` is fine. later, try `(0..n).map(...).collect::<Result<Vec<_>, _>>()?`.
</details>

<details><summary>🌀 exercise 7 (stretch): compression pointers</summary>

if the top two bits of a length byte are `11`, that byte and the next one form a 14-bit offset.
jump there to keep reading, but the reader's cursor should end up just after the 2 pointer bytes, not after the jumped-to name.
guard against loops: cap the number of jumps (e.g. 64) and return `ParseError::PointerLoop`.
</details>

## 📚 reading

- [the rust book](https://doc.rust-lang.org/book/): chapters 4 (ownership), 6 (enums), 9 (errors), 10 (lifetimes)
- [rfc 1035, section 4.1](https://www.rfc-editor.org/rfc/rfc1035#section-4.1): the dns wire format
