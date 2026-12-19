# Loader Probe

A test plugin for HorizonMods and the game ports it supports. It does nothing to the game. When a game port's plugin loader loads it, it appends one line
(the program's name and process id) to `horizon/logs/probe.txt` beside the program that loaded it. If that line is there,
the loader works for that port.

It uses no game memory, no hooks and no menu. HorizonMods' pack format asks every plugin to list at least one permission,
so the pack declares `memory.read`, which this plugin does not actually use.

Windows x64 only. MIT licence.

One crate, two builds: on Windows it is `hz_probe.dll` (Darner's `mods` folder, the `xinput1_4.dll` proxy used for larp and its
forks); on Linux it is `libhz_probe.so`, a PengVIn mod (ABI v1) with its `mod.toml`. The Linux line goes to the mod's data
folder, `<mods folder>/.pengvin/data/hz_probe/probe.txt`.
