# Third-party software

The table records the license expressions supplied by the crates in the locked
Linux x86-64 Cargo graph, including development and build dependencies.
The project license applies to the original project code. Third-party code
retains its own terms. For an OR expression select a permitted alternative.
For an AND expression preserve both sets of obligations.

Before distributing binaries, include the applicable upstream copyright,
license and NOTICE files from the resolved sources. Recheck other targets,
features and package updates with
`cargo metadata --locked --format-version 1 --filter-platform x86_64-unknown-linux-gnu`.
This list is an inventory for a source release, not a binary notice bundle.

The desktop dynamically links [Qt 6](https://doc.qt.io/qt-6/licensing.html).
Use the LGPL-3.0 or GPL-3.0 option offered for the selected open-source
modules and retain Qt's own third-party notices when bundling libraries.
The desktop portal, D-Bus service and window manager are host services. No compositor or portal implementation is bundled here.

| Crate | Version | Declared license |
| --- | --- | --- |
| [anstream](https://crates.io/crates/anstream/1.0.1) | 1.0.1 | MIT OR Apache-2.0 |
| [anstyle](https://crates.io/crates/anstyle/1.0.15) | 1.0.15 | MIT OR Apache-2.0 |
| [anstyle-parse](https://crates.io/crates/anstyle-parse/1.0.1) | 1.0.1 | MIT OR Apache-2.0 |
| [anstyle-query](https://crates.io/crates/anstyle-query/1.1.6) | 1.1.6 | MIT OR Apache-2.0 |
| [anyhow](https://crates.io/crates/anyhow/1.0.105) | 1.0.105 | MIT OR Apache-2.0 |
| [async-broadcast](https://crates.io/crates/async-broadcast/0.7.2) | 0.7.2 | MIT OR Apache-2.0 |
| [async-recursion](https://crates.io/crates/async-recursion/1.2.0) | 1.2.0 | MIT OR Apache-2.0 |
| [async-trait](https://crates.io/crates/async-trait/0.1.95) | 0.1.95 | MIT OR Apache-2.0 |
| [bitflags](https://crates.io/crates/bitflags/2.13.2) | 2.13.2 | MIT OR Apache-2.0 |
| [bytes](https://crates.io/crates/bytes/1.12.2) | 1.12.2 | MIT |
| [cfg-if](https://crates.io/crates/cfg-if/1.0.5) | 1.0.5 | MIT OR Apache-2.0 |
| [clap](https://crates.io/crates/clap/4.6.10) | 4.6.10 | MIT OR Apache-2.0 |
| [clap_builder](https://crates.io/crates/clap_builder/4.6.10) | 4.6.10 | MIT OR Apache-2.0 |
| [clap_derive](https://crates.io/crates/clap_derive/4.6.9) | 4.6.9 | MIT OR Apache-2.0 |
| [clap_lex](https://crates.io/crates/clap_lex/1.1.2) | 1.1.2 | MIT OR Apache-2.0 |
| [colorchoice](https://crates.io/crates/colorchoice/1.0.6) | 1.0.6 | MIT OR Apache-2.0 |
| [endi](https://crates.io/crates/endi/1.1.1) | 1.1.1 | MIT |
| [enumflags2](https://crates.io/crates/enumflags2/0.7.12) | 0.7.12 | MIT OR Apache-2.0 |
| [enumflags2_derive](https://crates.io/crates/enumflags2_derive/0.7.12) | 0.7.12 | MIT OR Apache-2.0 |
| [equivalent](https://crates.io/crates/equivalent/1.0.3) | 1.0.3 | Apache-2.0 OR MIT |
| [errno](https://crates.io/crates/errno/0.3.15) | 0.3.15 | MIT OR Apache-2.0 |
| [event-listener](https://crates.io/crates/event-listener/5.4.2) | 5.4.2 | Apache-2.0 OR MIT |
| [event-listener-strategy](https://crates.io/crates/event-listener-strategy/0.5.4) | 0.5.4 | Apache-2.0 OR MIT |
| [fastrand](https://crates.io/crates/fastrand/2.5.0) | 2.5.0 | Apache-2.0 OR MIT |
| [futures-core](https://crates.io/crates/futures-core/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-io](https://crates.io/crates/futures-io/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-lite](https://crates.io/crates/futures-lite/2.7.0) | 2.7.0 | Apache-2.0 OR MIT |
| [futures-macro](https://crates.io/crates/futures-macro/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-task](https://crates.io/crates/futures-task/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [futures-util](https://crates.io/crates/futures-util/0.3.34) | 0.3.34 | MIT OR Apache-2.0 |
| [gethostname](https://crates.io/crates/gethostname/1.1.0) | 1.1.0 | Apache-2.0 |
| [getrandom](https://crates.io/crates/getrandom/0.4.4) | 0.4.4 | MIT OR Apache-2.0 |
| [hashbrown](https://crates.io/crates/hashbrown/0.17.2) | 0.17.2 | MIT OR Apache-2.0 |
| [heck](https://crates.io/crates/heck/0.5.0) | 0.5.0 | MIT OR Apache-2.0 |
| [hex](https://crates.io/crates/hex/0.4.3) | 0.4.3 | MIT OR Apache-2.0 |
| [indexmap](https://crates.io/crates/indexmap/2.15.0) | 2.15.0 | Apache-2.0 OR MIT |
| [is_terminal_polyfill](https://crates.io/crates/is_terminal_polyfill/1.70.2) | 1.70.2 | MIT OR Apache-2.0 |
| [itoa](https://crates.io/crates/itoa/1.0.19) | 1.0.19 | MIT OR Apache-2.0 |
| [libc](https://crates.io/crates/libc/0.2.192) | 0.2.192 | MIT OR Apache-2.0 |
| [linux-raw-sys](https://crates.io/crates/linux-raw-sys/0.12.1) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [memchr](https://crates.io/crates/memchr/2.8.4) | 2.8.4 | Unlicense OR MIT |
| [mio](https://crates.io/crates/mio/1.2.6) | 1.2.6 | MIT |
| [once_cell](https://crates.io/crates/once_cell/1.21.4) | 1.21.4 | MIT OR Apache-2.0 |
| [ordered-stream](https://crates.io/crates/ordered-stream/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [parking](https://crates.io/crates/parking/2.2.1) | 2.2.1 | Apache-2.0 OR MIT |
| [pin-project-lite](https://crates.io/crates/pin-project-lite/0.2.19) | 0.2.19 | Apache-2.0 OR MIT |
| [proc-macro-crate](https://crates.io/crates/proc-macro-crate/3.5.0) | 3.5.0 | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.113) | 1.0.113 | MIT OR Apache-2.0 |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 |
| [rustix](https://crates.io/crates/rustix/1.1.7) | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| [serde](https://crates.io/crates/serde/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_core](https://crates.io/crates/serde_core/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_derive](https://crates.io/crates/serde_derive/1.0.230) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json/1.0.157) | 1.0.157 | MIT OR Apache-2.0 |
| [serde_repr](https://crates.io/crates/serde_repr/0.1.21) | 0.1.21 | MIT OR Apache-2.0 |
| [signal-hook-registry](https://crates.io/crates/signal-hook-registry/1.4.9) | 1.4.9 | MIT OR Apache-2.0 |
| [slab](https://crates.io/crates/slab/0.4.12) | 0.4.12 | MIT |
| [socket2](https://crates.io/crates/socket2/0.6.7) | 0.6.7 | MIT OR Apache-2.0 |
| [strsim](https://crates.io/crates/strsim/0.11.1) | 0.11.1 | MIT |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/3.0.11) | 3.0.11 | MIT OR Apache-2.0 |
| [tempfile](https://crates.io/crates/tempfile/3.27.0) | 3.27.0 | MIT OR Apache-2.0 |
| [tokio](https://crates.io/crates/tokio/1.55.0) | 1.55.0 | MIT |
| [tokio-macros](https://crates.io/crates/tokio-macros/2.7.2) | 2.7.2 | MIT |
| [toml_datetime](https://crates.io/crates/toml_datetime/1.1.3+spec-1.1.0) | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_edit](https://crates.io/crates/toml_edit/0.25.22+spec-1.1.0) | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 |
| [toml_parser](https://crates.io/crates/toml_parser/1.1.7+spec-1.1.0) | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 |
| [tracing](https://crates.io/crates/tracing/0.1.45) | 0.1.45 | MIT |
| [tracing-attributes](https://crates.io/crates/tracing-attributes/0.1.32) | 0.1.32 | MIT |
| [tracing-core](https://crates.io/crates/tracing-core/0.1.37) | 0.1.37 | MIT |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.27) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [utf8parse](https://crates.io/crates/utf8parse/0.2.2) | 0.2.2 | Apache-2.0 OR MIT |
| [uuid](https://crates.io/crates/uuid/1.30.0) | 1.30.0 | Apache-2.0 OR MIT |
| [winnow](https://crates.io/crates/winnow/1.0.5) | 1.0.5 | MIT |
| [x11rb](https://crates.io/crates/x11rb/0.14.0) | 0.14.0 | MIT OR Apache-2.0 |
| [x11rb-protocol](https://crates.io/crates/x11rb-protocol/0.14.0) | 0.14.0 | MIT OR Apache-2.0 |
| [xkeysym](https://crates.io/crates/xkeysym/0.2.1) | 0.2.1 | MIT OR Apache-2.0 OR Zlib |
| [zbus](https://crates.io/crates/zbus/5.19.0) | 5.19.0 | MIT |
| [zbus_macros](https://crates.io/crates/zbus_macros/5.19.0) | 5.19.0 | MIT |
| [zbus_names](https://crates.io/crates/zbus_names/4.3.5) | 4.3.5 | MIT |
| [zcheapstr](https://crates.io/crates/zcheapstr/1.4.0) | 1.4.0 | MIT |
| [zmij](https://crates.io/crates/zmij/1.0.23) | 1.0.23 | MIT |
| [zvariant](https://crates.io/crates/zvariant/5.15.1) | 5.15.1 | MIT |
| [zvariant_derive](https://crates.io/crates/zvariant_derive/5.15.1) | 5.15.1 | MIT |
| [zvariant_utils](https://crates.io/crates/zvariant_utils/4.2.0) | 4.2.0 | MIT |
