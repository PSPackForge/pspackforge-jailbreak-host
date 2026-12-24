# Third-Party Notices — PSPackForge Jailbreak Host (Tauri v2 Edition)

Copyright © 2026 PSPackForge · Enyutech LLC. Author: David Rodriguez. All rights reserved.

PSPackForge Jailbreak Host is distributed under the **PolyForm Noncommercial License 1.0.0** (see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE)). This Tauri v2 desktop edition links against permissive and file-level weak-copyleft (`MPL-2.0`, unmodified) Rust crates and permissive npm frontend libraries (`MIT`, `ISC`, `Apache-2.0`, `OFL-1.1`). **No GPL, LGPL, AGPL, or proprietary third-party code is linked or bundled.**

## 1. File-Level Weak Copyleft (`MPL-2.0`, Unmodified Upstream Crates)

The following Tauri transitive crates are licensed under the Mozilla Public License 2.0 (`MPL-2.0`). PSPackForge Jailbreak Host uses them unmodified via crates.io; their upstream source repositories are listed below:

- `cssparser` `0.38.0` — <https://github.com/servo/rust-cssparser> (MPL-2.0)
- `cssparser-macros` `0.7.1` — <https://github.com/servo/rust-cssparser> (MPL-2.0)
- `dtoa-short` `0.3.5` — <https://github.com/upsuper/dtoa-short> (MPL-2.0)
- `option-ext` `0.2.0` — <https://github.com/soc/option-ext.git> (MPL-2.0)
- `selectors` `0.41.0` — <https://github.com/servo/stylo> (MPL-2.0)

## 3. Special Rust Crate Notices

### 3.1 `ring` (0.17.14) — `Apache-2.0 AND ISC`

```text
*ring* uses an "ISC" license, like BoringSSL used to use, for new code
files. See LICENSE-other-bits for the text of that license.

See LICENSE-BoringSSL for code that was sourced from BoringSSL under the
Apache 2.0 license. Some code that was sourced from BoringSSL under the ISC
license. In each case, the license info is at the top of the file.

See src/polyfill/once_cell/LICENSE-APACHE and src/polyfill/once_cell/LICENSE-MIT
for the license to code that was sourced from the once_cell project.
```

### 3.2 `cfg_aliases` (0.2.2) — `MIT` (`NOTICES.md`)

```text
# 3rd Party Notices

The `cfg_aliases!` macro uses a lot of the code from [`tectonic_cfg_support::target_cfg!`] macro which is under the following license:

[`tectonic_cfg_support::target_cfg!`]: https://github.com/tectonic-typesetting/tectonic/blob/f2439b936470ad27bdf92882064bc4702ee01899/cfg_support/src/lib.rs#L166

    tectonic_cfg_support is licensed under the MIT License.

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the “Software”), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.
---
```

## 4. Frontend Libraries & Fonts (npm)

- `react`, `react-dom` (`MIT`) · `lucide-react` (`ISC`) · `tailwindcss` (`MIT`) · `@tauri-apps/api`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-opener`, `@tauri-apps/plugin-process`, `@tauri-apps/plugin-updater` (`Apache-2.0 OR MIT`)
- `@fontsource/space-grotesk`, `@fontsource/plus-jakarta-sans`, `@fontsource/jetbrains-mono` (`OFL-1.1` font data / `MIT` package wrapper)

## 5. Complete Resolved Host Rust Crate Inventory (`aarch64-apple-darwin`)

Total resolved third-party Rust packages on host target: **320** (320 shipped `normal`/`build`, 0 `dev-only`).

| Crate | Version | Scope | SPDX License | Repository / Homepage |
| :--- | :--- | :--- | :--- | :--- |
| `adler2` | `2.0.1` | shipped | `0BSD OR MIT OR Apache-2.0` | <https://github.com/oyvindln/adler2> |
| `aho-corasick` | `1.1.5` | shipped | `Unlicense OR MIT` | <https://github.com/BurntSushi/aho-corasick> |
| `alloc-no-stdlib` | `3.0.0` | shipped | `BSD-3-Clause` | <https://github.com/dropbox/rust-alloc-no-stdlib> |
| `alloc-stdlib` | `0.3.0` | shipped | `BSD-3-Clause` | <https://github.com/dropbox/rust-alloc-no-stdlib> |
| `anyhow` | `1.0.105` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/anyhow> |
| `async-compression` | `0.4.54` | shipped | `MIT OR Apache-2.0` | <https://github.com/Nullus157/async-compression> |
| `atomic-waker` | `1.1.2` | shipped | `Apache-2.0 OR MIT` | <https://github.com/smol-rs/atomic-waker> |
| `autocfg` | `1.5.2` | shipped | `Apache-2.0 OR MIT` | <https://github.com/cuviper/autocfg> |
| `base64` | `0.21.7` | shipped | `MIT OR Apache-2.0` | <https://github.com/marshallpierce/rust-base64> |
| `base64` | `0.22.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/marshallpierce/rust-base64> |
| `base64` | `0.23.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/marshallpierce/rust-base64> |
| `bit-set` | `0.11.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/contain-rs/bit-vec> |
| `bit-vec` | `0.10.2` | shipped | `Apache-2.0 OR MIT` | <https://github.com/contain-rs/bit-vec> |
| `bitflags` | `2.13.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/bitflags/bitflags> |
| `block-buffer` | `0.12.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/RustCrypto/utils> |
| `block2` | `0.6.2` | shipped | `MIT` | <https://github.com/madsmtm/objc2> |
| `brotli` | `9.1.6` | shipped | `BSD-3-Clause AND MIT` | <https://github.com/dropbox/rust-brotli> |
| `brotli-decompressor` | `6.4.2` | shipped | `BSD-3-Clause/MIT` | <https://github.com/dropbox/rust-brotli-decompressor> |
| `bumpalo` | `3.20.4` | shipped | `MIT OR Apache-2.0` | <https://github.com/fitzgen/bumpalo> |
| `bytemuck` | `1.25.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/Lokathor/bytemuck> |
| `byteorder` | `1.5.1` | shipped | `Unlicense OR MIT` | <https://github.com/BurntSushi/byteorder> |
| `byteorder-lite` | `0.1.0` | shipped | `Unlicense OR MIT` | <https://github.com/image-rs/byteorder-lite> |
| `bytes` | `1.12.2` | shipped | `MIT` | <https://github.com/tokio-rs/bytes> |
| `camino` | `1.2.6` | shipped | `MIT OR Apache-2.0` | <https://github.com/camino-rs/camino> |
| `cargo-platform` | `0.3.5` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/cargo> |
| `cargo_metadata` | `0.23.1` | shipped | `MIT` | <https://github.com/oli-obk/cargo_metadata> |
| `cargo_toml` | `1.0.1` | shipped | `Apache-2.0 OR MIT` | <https://gitlab.com/lib.rs/cargo_toml> |
| `cc` | `1.15.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/cc-rs> |
| `cfb` | `0.14.0` | shipped | `MIT` | <https://github.com/mdsteele/rust-cfb> |
| `cfg-if` | `1.0.5` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/cfg-if> |
| `cfg_aliases` | `0.2.2` | shipped | `MIT` | <https://github.com/katharostech/cfg_aliases> |
| `chacha20` | `0.10.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/RustCrypto/stream-ciphers> |
| `chrono` | `0.4.46` | shipped | `MIT OR Apache-2.0` | <https://github.com/chronotope/chrono> |
| `compression-codecs` | `0.4.49` | shipped | `MIT OR Apache-2.0` | <https://github.com/Nullus157/async-compression> |
| `compression-core` | `0.4.34` | shipped | `MIT OR Apache-2.0` | <https://github.com/Nullus157/async-compression> |
| `const-oid` | `0.10.3` | shipped | `Apache-2.0 OR MIT` | <https://github.com/RustCrypto/formats> |
| `cookie` | `0.18.4` | shipped | `MIT OR Apache-2.0` | <https://github.com/SergioBenitez/cookie-rs> |
| `core-foundation` | `0.10.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/core-foundation-rs> |
| `core-foundation-sys` | `0.8.7` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/core-foundation-rs> |
| `core-graphics` | `0.25.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/core-foundation-rs> |
| `core-graphics-types` | `0.2.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/core-foundation-rs> |
| `cpufeatures` | `0.3.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/RustCrypto/utils> |
| `crc32fast` | `1.5.6` | shipped | `MIT OR Apache-2.0` | <https://github.com/srijs/rust-crc32fast> |
| `crossbeam-channel` | `0.5.17` | shipped | `MIT OR Apache-2.0` | <https://github.com/crossbeam-rs/crossbeam> |
| `crossbeam-utils` | `0.8.23` | shipped | `MIT OR Apache-2.0` | <https://github.com/crossbeam-rs/crossbeam> |
| `crypto-common` | `0.2.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/RustCrypto/traits> |
| `cssparser` | `0.38.0` | shipped | `MPL-2.0` | <https://github.com/servo/rust-cssparser> |
| `cssparser-macros` | `0.7.1` | shipped | `MPL-2.0` | <https://github.com/servo/rust-cssparser> |
| `ctor` | `1.0.15` | shipped | `Apache-2.0 OR MIT` | <https://github.com/mmastrac/linktime> |
| `darling` | `0.24.1` | shipped | `MIT` | <https://github.com/TedDriggs/darling> |
| `darling_core` | `0.24.1` | shipped | `MIT` | <https://github.com/TedDriggs/darling> |
| `darling_macro` | `0.24.1` | shipped | `MIT` | <https://github.com/TedDriggs/darling> |
| `deranged` | `0.5.9` | shipped | `MIT OR Apache-2.0` | <https://github.com/jhpratt/deranged> |
| `derive_more` | `2.1.1` | shipped | `MIT` | <https://github.com/JelteF/derive_more> |
| `derive_more-impl` | `2.1.1` | shipped | `MIT` | <https://github.com/JelteF/derive_more> |
| `digest` | `0.11.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/RustCrypto/traits> |
| `dirs` | `7.0.0` | shipped | `MIT OR Apache-2.0` | <https://codeberg.org/dirs/dirs-rs> |
| `dirs-sys` | `0.5.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/dirs-dev/dirs-sys-rs> |
| `dispatch2` | `0.3.1` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `displaydoc` | `0.2.7` | shipped | `MIT OR Apache-2.0` | <https://github.com/yaahc/displaydoc> |
| `dom_query` | `0.30.1` | shipped | `MIT` | <https://github.com/niklak/dom_query> |
| `dpi` | `0.1.2` | shipped | `Apache-2.0 AND MIT` | <https://github.com/rust-windowing/winit> |
| `dtoa` | `1.0.11` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/dtoa> |
| `dtoa-short` | `0.3.5` | shipped | `MPL-2.0` | <https://github.com/upsuper/dtoa-short> |
| `dunce` | `1.0.5` | shipped | `CC0-1.0 OR MIT-0 OR Apache-2.0` | <https://gitlab.com/kornelski/dunce> |
| `dyn-clone` | `1.0.20` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/dyn-clone> |
| `embed-resource` | `3.0.12` | shipped | `MIT` | <https://github.com/nabijaczleweli/rust-embed-resource> |
| `embed_plist` | `1.2.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/nvzqz/embed-plist-rs> |
| `equivalent` | `1.0.3` | shipped | `Apache-2.0 OR MIT` | <https://github.com/indexmap-rs/equivalent> |
| `erased-serde` | `0.4.12` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/erased-serde> |
| `errno` | `0.3.15` | shipped | `MIT OR Apache-2.0` | <https://github.com/lambda-fairy/rust-errno> |
| `fastrand` | `2.5.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/smol-rs/fastrand> |
| `fdeflate` | `0.3.7` | shipped | `MIT OR Apache-2.0` | <https://github.com/image-rs/fdeflate> |
| `filetime` | `0.2.30` | shipped | `MIT/Apache-2.0` | <https://github.com/alexcrichton/filetime> |
| `find-msvc-tools` | `0.1.18` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/cc-rs> |
| `flate2` | `1.1.11` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/flate2-rs> |
| `fnv` | `1.0.7` | shipped | `Apache-2.0 / MIT` | <https://github.com/servo/rust-fnv> |
| `foldhash` | `0.2.0` | shipped | `Zlib` | <https://github.com/orlp/foldhash> |
| `foreign-types` | `0.5.0` | shipped | `MIT/Apache-2.0` | <https://github.com/sfackler/foreign-types> |
| `foreign-types-macros` | `0.2.4` | shipped | `MIT/Apache-2.0` | <https://github.com/sfackler/foreign-types> |
| `foreign-types-shared` | `0.3.1` | shipped | `MIT/Apache-2.0` | <https://github.com/sfackler/foreign-types> |
| `form_urlencoded` | `1.2.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/rust-url> |
| `futures-channel` | `0.3.34` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/futures-rs> |
| `futures-core` | `0.3.34` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/futures-rs> |
| `futures-io` | `0.3.34` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/futures-rs> |
| `futures-macro` | `0.3.34` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/futures-rs> |
| `futures-sink` | `0.3.34` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/futures-rs> |
| `futures-task` | `0.3.34` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/futures-rs> |
| `futures-util` | `0.3.34` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/futures-rs> |
| `getrandom` | `0.2.17` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-random/getrandom> |
| `getrandom` | `0.3.4` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-random/getrandom> |
| `getrandom` | `0.4.4` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-random/getrandom> |
| `glob` | `0.3.4` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/glob> |
| `hashbrown` | `0.12.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/hashbrown> |
| `hashbrown` | `0.17.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/hashbrown> |
| `heck` | `0.5.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/withoutboats/heck> |
| `html5ever` | `0.40.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/html5ever> |
| `http` | `1.6.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/hyperium/http> |
| `http-body` | `1.1.0` | shipped | `MIT` | <https://github.com/hyperium/http-body> |
| `http-body-util` | `0.1.5` | shipped | `MIT` | <https://github.com/hyperium/http-body> |
| `httparse` | `1.10.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/seanmonstar/httparse> |
| `hybrid-array` | `0.4.16` | shipped | `MIT OR Apache-2.0` | <https://github.com/RustCrypto/hybrid-array> |
| `hyper` | `1.13.1` | shipped | `MIT` | <https://github.com/hyperium/hyper> |
| `hyper-rustls` | `0.27.11` | shipped | `Apache-2.0 OR ISC OR MIT` | <https://github.com/rustls/hyper-rustls> |
| `hyper-util` | `0.1.22` | shipped | `MIT` | <https://github.com/hyperium/hyper-util> |
| `iana-time-zone` | `0.1.65` | shipped | `MIT OR Apache-2.0` | <https://github.com/strawlab/iana-time-zone> |
| `ico` | `0.6.0` | shipped | `MIT` | <https://github.com/mdsteele/rust-ico> |
| `icu_collections` | `2.4.0` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `icu_locale_core` | `2.4.0` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `icu_normalizer` | `2.4.0` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `icu_normalizer_data` | `2.4.0` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `icu_properties` | `2.4.0` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `icu_properties_data` | `2.4.0` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `icu_provider` | `2.4.0` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `ident_case` | `1.0.1` | shipped | `MIT/Apache-2.0` | <https://github.com/TedDriggs/ident_case> |
| `idna` | `1.1.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/rust-url/> |
| `idna_adapter` | `1.2.2` | shipped | `Apache-2.0 OR MIT` | <https://github.com/hsivonen/idna_adapter> |
| `image` | `0.25.10` | shipped | `MIT OR Apache-2.0` | <https://github.com/image-rs/image> |
| `indexmap` | `1.9.3` | shipped | `Apache-2.0 OR MIT` | <https://github.com/bluss/indexmap> |
| `indexmap` | `2.15.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/indexmap-rs/indexmap> |
| `infer` | `0.22.0` | shipped | `MIT` | <https://github.com/bojand/infer> |
| `ipnet` | `2.12.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/krisprice/ipnet> |
| `itoa` | `1.0.19` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/itoa> |
| `json-patch` | `5.0.0` | shipped | `MIT/Apache-2.0` | <https://github.com/idubrov/json-patch> |
| `jsonptr` | `0.8.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/chanced/jsonptr> |
| `keyboard-types` | `0.8.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-windowing/keyboard-types> |
| `libc` | `0.2.192` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/libc> |
| `litemap` | `0.8.3` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `lock_api` | `0.4.14` | shipped | `MIT OR Apache-2.0` | <https://github.com/Amanieu/parking_lot> |
| `log` | `0.4.35` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/log> |
| `lru-slab` | `0.1.3` | shipped | `MIT OR Apache-2.0 OR Zlib` | <https://github.com/Ralith/lru-slab> |
| `markup5ever` | `0.40.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/html5ever> |
| `memchr` | `2.8.4` | shipped | `Unlicense OR MIT` | <https://github.com/BurntSushi/memchr> |
| `mime` | `0.3.18` | shipped | `MIT OR Apache-2.0` | <https://github.com/hyperium/mime> |
| `minisign-verify` | `0.3.2` | shipped | `MIT` | <https://github.com/jedisct1/rust-minisign-verify> |
| `miniz_oxide` | `0.8.9` | shipped | `MIT OR Zlib OR Apache-2.0` | <https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide> |
| `miniz_oxide` | `0.9.1` | shipped | `MIT OR Zlib OR Apache-2.0` | <https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide> |
| `mio` | `1.2.6` | shipped | `MIT` | <https://github.com/tokio-rs/mio> |
| `moxcms` | `0.8.2` | shipped | `BSD-3-Clause OR Apache-2.0` | <https://github.com/awxkee/moxcms.git> |
| `muda` | `0.22.3` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/muda> |
| `new_debug_unreachable` | `1.0.6` | shipped | `MIT` | <https://github.com/mbrubeck/rust-debug-unreachable> |
| `num-conv` | `0.2.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/jhpratt/num-conv> |
| `num-traits` | `0.2.19` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-num/num-traits> |
| `objc2` | `0.6.5` | shipped | `MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-app-kit` | `0.3.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-core-foundation` | `0.3.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-core-graphics` | `0.3.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-encode` | `4.1.0` | shipped | `MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-exception-helper` | `0.1.1` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-foundation` | `0.3.2` | shipped | `MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-io-surface` | `0.3.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-osa-kit` | `0.3.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-quartz-core` | `0.3.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-uniform-type-identifiers` | `0.3.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `objc2-web-kit` | `0.3.2` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/madsmtm/objc2> |
| `once_cell` | `1.21.4` | shipped | `MIT OR Apache-2.0` | <https://github.com/matklad/once_cell> |
| `open` | `5.4.5` | shipped | `MIT` | <https://github.com/Byron/open-rs> |
| `option-ext` | `0.2.0` | shipped | `MPL-2.0` | <https://github.com/soc/option-ext.git> |
| `osakit` | `0.3.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/mdevils/rust-osakit> |
| `parking_lot` | `0.12.5` | shipped | `MIT OR Apache-2.0` | <https://github.com/Amanieu/parking_lot> |
| `parking_lot_core` | `0.9.12` | shipped | `MIT OR Apache-2.0` | <https://github.com/Amanieu/parking_lot> |
| `pem` | `3.0.6` | shipped | `MIT` | <https://github.com/jcreekmore/pem-rs.git> |
| `percent-encoding` | `2.3.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/rust-url/> |
| `phf` | `0.14.0` | shipped | `MIT` | <https://github.com/rust-phf/rust-phf> |
| `phf_codegen` | `0.14.0` | shipped | `MIT` | <https://github.com/rust-phf/rust-phf> |
| `phf_generator` | `0.14.0` | shipped | `MIT` | <https://github.com/rust-phf/rust-phf> |
| `phf_macros` | `0.14.0` | shipped | `MIT` | <https://github.com/rust-phf/rust-phf> |
| `phf_shared` | `0.14.0` | shipped | `MIT` | <https://github.com/rust-phf/rust-phf> |
| `pin-project-lite` | `0.2.19` | shipped | `Apache-2.0 OR MIT` | <https://github.com/taiki-e/pin-project-lite> |
| `plist` | `1.11.0` | shipped | `MIT` | <https://github.com/ebarnard/rust-plist/> |
| `png` | `0.18.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/image-rs/image-png> |
| `potential_utf` | `0.1.6` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `powerfmt` | `0.2.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/jhpratt/powerfmt> |
| `precomputed-hash` | `0.1.1` | shipped | `MIT` | <https://github.com/emilio/precomputed-hash> |
| `proc-macro2` | `1.0.107` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/proc-macro2> |
| `pxfm` | `0.2.3` | shipped | `BSD-3-Clause OR Apache-2.0` | <https://github.com/awxkee/pxfm> |
| `quick-xml` | `0.42.0` | shipped | `MIT` | <https://github.com/tafia/quick-xml> |
| `quinn` | `0.11.12` | shipped | `MIT OR Apache-2.0` | <https://github.com/quinn-rs/quinn> |
| `quinn-proto` | `0.11.19` | shipped | `MIT OR Apache-2.0` | <https://github.com/quinn-rs/quinn> |
| `quinn-udp` | `0.5.16` | shipped | `MIT OR Apache-2.0` | <https://github.com/quinn-rs/quinn> |
| `quote` | `1.0.47` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/quote> |
| `rand` | `0.10.5` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-random/rand> |
| `rand_core` | `0.10.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-random/rand_core> |
| `rand_pcg` | `0.10.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-random/rngs> |
| `raw-window-handle` | `0.6.2` | shipped | `MIT OR Apache-2.0 OR Zlib` | <https://github.com/rust-windowing/raw-window-handle> |
| `rcgen` | `0.13.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/rustls/rcgen> |
| `regex` | `1.13.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/regex> |
| `regex-automata` | `0.4.19` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/regex> |
| `regex-syntax` | `0.8.12` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/regex> |
| `reqwest` | `0.12.28` | shipped | `MIT OR Apache-2.0` | <https://github.com/seanmonstar/reqwest> |
| `reqwest` | `0.13.5` | shipped | `MIT OR Apache-2.0` | <https://github.com/seanmonstar/reqwest> |
| `rfd` | `0.18.0` | shipped | `MIT` | <https://github.com/PolyMeilex/rfd> |
| `ring` | `0.17.14` | shipped | `Apache-2.0 AND ISC` | <https://github.com/briansmith/ring> |
| `rustc-hash` | `2.1.5` | shipped | `Apache-2.0 OR MIT` | <https://github.com/rust-lang/rustc-hash> |
| `rustc_version` | `0.4.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/djc/rustc-version-rs> |
| `rustix` | `1.1.7` | shipped | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | <https://github.com/bytecodealliance/rustix> |
| `rustls` | `0.23.49` | shipped | `Apache-2.0 OR ISC OR MIT` | <https://github.com/rustls/rustls> |
| `rustls-native-certs` | `0.8.5` | shipped | `Apache-2.0 OR ISC OR MIT` | <https://github.com/rustls/rustls-native-certs> |
| `rustls-pki-types` | `1.16.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/rustls/pki-types> |
| `rustls-platform-verifier` | `0.7.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/rustls/rustls-platform-verifier> |
| `rustls-webpki` | `0.103.17` | shipped | `ISC` | <https://github.com/rustls/webpki> |
| `ryu` | `1.0.23` | shipped | `Apache-2.0 OR BSL-1.0` | <https://github.com/dtolnay/ryu> |
| `same-file` | `1.0.6` | shipped | `Unlicense/MIT` | <https://github.com/BurntSushi/same-file> |
| `schemars` | `0.8.22` | shipped | `MIT` | <https://github.com/GREsau/schemars> |
| `schemars_derive` | `0.8.22` | shipped | `MIT` | <https://github.com/GREsau/schemars> |
| `scopeguard` | `1.2.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/bluss/scopeguard> |
| `security-framework` | `3.7.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/kornelski/rust-security-framework> |
| `security-framework-sys` | `2.17.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/kornelski/rust-security-framework> |
| `selectors` | `0.41.0` | shipped | `MPL-2.0` | <https://github.com/servo/stylo> |
| `semver` | `1.0.28` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/semver> |
| `serde` | `1.0.230` | shipped | `MIT OR Apache-2.0` | <https://github.com/serde-rs/serde> |
| `serde-untagged` | `0.1.9` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/serde-untagged> |
| `serde_core` | `1.0.230` | shipped | `MIT OR Apache-2.0` | <https://github.com/serde-rs/serde> |
| `serde_derive` | `1.0.230` | shipped | `MIT OR Apache-2.0` | <https://github.com/serde-rs/serde> |
| `serde_derive_internals` | `0.29.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/serde-rs/serde> |
| `serde_json` | `1.0.157` | shipped | `MIT OR Apache-2.0` | <https://github.com/serde-rs/json> |
| `serde_repr` | `0.1.21` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/serde-repr> |
| `serde_spanned` | `1.1.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/toml-rs/toml> |
| `serde_urlencoded` | `0.7.1` | shipped | `MIT/Apache-2.0` | <https://github.com/nox/serde_urlencoded> |
| `serde_with` | `3.25.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/jonasbb/serde_with/> |
| `serde_with_macros` | `3.25.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/jonasbb/serde_with/> |
| `serialize-to-javascript` | `0.1.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/chippers/serialize-to-javascript> |
| `serialize-to-javascript-impl` | `0.1.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/chippers/serialize-to-javascript> |
| `servo_arc` | `0.5.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/stylo> |
| `sha2` | `0.11.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/RustCrypto/hashes> |
| `shlex` | `2.0.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/comex/rust-shlex> |
| `signal-hook-registry` | `1.4.9` | shipped | `MIT OR Apache-2.0` | <https://github.com/vorner/signal-hook> |
| `simd-adler32` | `0.3.10` | shipped | `MIT` | <https://github.com/mcountryman/simd-adler32> |
| `siphasher` | `1.0.6` | shipped | `MIT OR Apache-2.0` | <https://github.com/jedisct1/rust-siphash> |
| `slab` | `0.4.12` | shipped | `MIT` | <https://github.com/tokio-rs/slab> |
| `smallvec` | `1.16.7` | shipped | `MIT OR Apache-2.0` | <https://github.com/smallvec/smallvec> |
| `socket2` | `0.6.7` | shipped | `MIT OR Apache-2.0` | <https://github.com/rust-lang/socket2> |
| `stable_deref_trait` | `1.2.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/storyyeller/stable_deref_trait> |
| `static_vcruntime` | `3.0.0` | shipped | `MIT OR Apache-2.0 OR Zlib` | <https://github.com/ChrisDenton/static_vcruntime> |
| `string_cache` | `0.11.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/string-cache> |
| `string_cache_codegen` | `0.11.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/string-cache> |
| `strsim` | `0.11.1` | shipped | `MIT` | <https://github.com/rapidfuzz/strsim-rs> |
| `subtle` | `2.6.1` | shipped | `BSD-3-Clause` | <https://github.com/dalek-cryptography/subtle> |
| `swift-rs` | `1.0.9` | shipped | `MIT OR Apache-2.0` | <https://github.com/Brendonovich/swift-rs> |
| `syn` | `2.0.119` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/syn> |
| `syn` | `3.0.10` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/syn> |
| `sync_wrapper` | `1.0.3` | shipped | `Apache-2.0` | <https://github.com/Actyx/sync_wrapper> |
| `synstructure` | `0.14.0` | shipped | `MIT` | <https://github.com/mystor/synstructure> |
| `system-configuration` | `0.8.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/mullvad/system-configuration-rs> |
| `system-configuration-sys` | `0.6.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/mullvad/system-configuration-rs> |
| `tao` | `0.38.0` | shipped | `Apache-2.0` | <https://github.com/tauri-apps/tao> |
| `tar` | `0.4.47` | shipped | `MIT OR Apache-2.0` | <https://github.com/composefs/tar-rs> |
| `tauri` | `2.13.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri> |
| `tauri-build` | `2.8.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri> |
| `tauri-codegen` | `2.8.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri> |
| `tauri-macros` | `2.8.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri> |
| `tauri-plugin` | `2.8.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri> |
| `tauri-plugin-dialog` | `2.9.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/plugins-workspace> |
| `tauri-plugin-fs` | `2.8.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/plugins-workspace> |
| `tauri-plugin-opener` | `2.7.3` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/plugins-workspace> |
| `tauri-plugin-process` | `2.4.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/plugins-workspace> |
| `tauri-plugin-updater` | `2.14.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/plugins-workspace> |
| `tauri-runtime` | `2.13.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri> |
| `tauri-runtime-wry` | `2.14.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri> |
| `tauri-utils` | `2.11.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri> |
| `tauri-winres` | `0.3.7` | shipped | `MIT` | <https://github.com/tauri-apps/winres> |
| `tempfile` | `3.27.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/Stebalien/tempfile> |
| `tendril` | `0.5.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/html5ever> |
| `thiserror` | `2.0.24` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/thiserror> |
| `thiserror-impl` | `2.0.24` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/thiserror> |
| `time` | `0.3.55` | shipped | `MIT OR Apache-2.0` | <https://github.com/time-rs/time> |
| `time-core` | `0.1.9` | shipped | `MIT OR Apache-2.0` | <https://github.com/time-rs/time> |
| `time-macros` | `0.2.32` | shipped | `MIT OR Apache-2.0` | <https://github.com/time-rs/time> |
| `tinystr` | `0.8.5` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `tinyvec` | `1.13.3` | shipped | `Zlib OR Apache-2.0 OR MIT` | <https://github.com/Lokathor/tinyvec> |
| `tokio` | `1.55.0` | shipped | `MIT` | <https://github.com/tokio-rs/tokio> |
| `tokio-macros` | `2.7.2` | shipped | `MIT` | <https://github.com/tokio-rs/tokio> |
| `tokio-rustls` | `0.26.6` | shipped | `MIT OR Apache-2.0` | <https://github.com/rustls/tokio-rustls> |
| `tokio-util` | `0.7.20` | shipped | `MIT` | <https://github.com/tokio-rs/tokio> |
| `toml` | `1.2.3+spec-1.1.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/toml-rs/toml> |
| `toml_datetime` | `1.1.3+spec-1.1.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/toml-rs/toml> |
| `toml_parser` | `1.1.7+spec-1.1.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/toml-rs/toml> |
| `toml_writer` | `1.2.0+spec-1.1.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/toml-rs/toml> |
| `tower` | `0.5.3` | shipped | `MIT` | <https://github.com/tower-rs/tower> |
| `tower-http` | `0.6.11` | shipped | `MIT` | <https://github.com/tower-rs/tower-http> |
| `tower-layer` | `0.3.3` | shipped | `MIT` | <https://github.com/tower-rs/tower> |
| `tower-service` | `0.3.3` | shipped | `MIT` | <https://github.com/tower-rs/tower> |
| `tracing` | `0.1.45` | shipped | `MIT` | <https://github.com/tokio-rs/tracing> |
| `tracing-attributes` | `0.1.32` | shipped | `MIT` | <https://github.com/tokio-rs/tracing> |
| `tracing-core` | `0.1.37` | shipped | `MIT` | <https://github.com/tokio-rs/tracing> |
| `tray-icon` | `0.27.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/tauri-apps/tray-icon> |
| `try-lock` | `0.2.5` | shipped | `MIT` | <https://github.com/seanmonstar/try-lock> |
| `typeid` | `1.0.3` | shipped | `MIT OR Apache-2.0` | <https://github.com/dtolnay/typeid> |
| `typenum` | `1.20.1` | shipped | `MIT OR Apache-2.0` | <https://github.com/paholg/typenum> |
| `unicode-ident` | `1.0.27` | shipped | `(MIT OR Apache-2.0) AND Unicode-3.0` | <https://github.com/dtolnay/unicode-ident> |
| `untrusted` | `0.9.0` | shipped | `ISC` | <https://github.com/briansmith/untrusted> |
| `url` | `2.5.9` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/rust-url> |
| `urlpattern` | `0.6.0` | shipped | `MIT` | <https://github.com/denoland/rust-urlpattern> |
| `utf8_iter` | `1.1.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/hsivonen/utf8_iter> |
| `utf_types` | `1.0.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/hsivonen/utf_types> |
| `uuid` | `1.30.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/uuid-rs/uuid> |
| `version_check` | `0.9.5` | shipped | `MIT/Apache-2.0` | <https://github.com/SergioBenitez/version_check> |
| `walkdir` | `2.5.1` | shipped | `Unlicense/MIT` | <https://github.com/BurntSushi/walkdir> |
| `want` | `0.3.2` | shipped | `MIT` | <https://github.com/seanmonstar/want> |
| `web-time` | `1.1.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/daxpedda/web-time> |
| `web_atoms` | `0.3.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/servo/html5ever> |
| `window-vibrancy` | `0.8.1` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/tauri-plugin-vibrancy> |
| `winnow` | `1.0.5` | shipped | `MIT` | <https://github.com/winnow-rs/winnow> |
| `writeable` | `0.6.4` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `wry` | `0.58.2` | shipped | `Apache-2.0 OR MIT` | <https://github.com/tauri-apps/wry> |
| `xattr` | `1.7.0` | shipped | `MIT OR Apache-2.0` | <https://github.com/Stebalien/xattr> |
| `yasna` | `0.5.2` | shipped | `MIT OR Apache-2.0` | <https://github.com/qnighy/yasna.rs> |
| `yoke` | `0.8.4` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `yoke-derive` | `0.8.4` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `zerofrom` | `0.1.8` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `zerofrom-derive` | `0.1.8` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `zeroize` | `1.9.2` | shipped | `Apache-2.0 OR MIT` | <https://github.com/RustCrypto/utils> |
| `zeroize_derive` | `1.5.0` | shipped | `Apache-2.0 OR MIT` | <https://github.com/RustCrypto/utils> |
| `zerotrie` | `0.2.5` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `zerovec` | `0.11.9` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `zerovec-derive` | `0.11.7` | shipped | `Unicode-3.0` | <https://github.com/unicode-org/icu4x> |
| `zip` | `2.6.1` | shipped | `MIT` | <https://github.com/zip-rs/zip2.git> |
| `zlib-rs` | `0.6.10` | shipped | `Zlib` | <https://github.com/trifectatechfoundation/zlib-rs> |
| `zmij` | `1.0.23` | shipped | `MIT` | <https://github.com/dtolnay/zmij> |
| `zopfli` | `0.8.4` | shipped | `Apache-2.0` | <https://github.com/zopfli-rs/zopfli> |
