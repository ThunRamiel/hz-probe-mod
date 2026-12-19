//! A test plugin for game ports' plugin loaders. When a port loads it, it appends one line (the program's name and process
//! id) to `horizon/logs/probe.txt` beside the program that loaded it, and does nothing else. On Windows it is a `.dll`
//! (Darner's `mods` folder, the `xinput1_4.dll` proxy for larp and others); on Linux it is a PengVIn mod (ABI v1), whose
//! line goes to the mod's own data folder, `.pengvin/data/hz_probe/probe.txt`.
#![allow(non_snake_case, clippy::missing_safety_doc)]

#[cfg(windows)]
mod windows;
#[cfg(target_os = "linux")]
mod linux;
