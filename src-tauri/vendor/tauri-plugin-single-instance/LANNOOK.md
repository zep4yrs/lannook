# Dependency note

LanNook builds the published tauri-plugin-single-instance 2.5.5 sources from
[plugins-workspace at 1281906](https://github.com/tauri-apps/plugins-workspace/tree/128190689dbe59b59d344e01bf07b00862aa3791/plugins/single-instance).
The plugin retains its original MIT or Apache-2.0 licensing. Both license texts are included.

The upstream crate pins its Linux D-Bus dependency to zbus 5. This snapshot
uses zbus 6.9 or later in the 6.x series to address RUSTSEC-2026-0724.
The Linux adapter uses the zbus 6 async connection and builder APIs via its default runtime. The Windows and macOS sources are unchanged.

Remove this directory and point Cargo back to the published plugin when the
upstream dependency supports the fixed version. Keep the same application
identifier so a second launch can activate an existing window.
