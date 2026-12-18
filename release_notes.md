## What's Changed
* **HODs with trailing junk bytes now load**: files with stale bytes after the last chunk (e.g. `vgr_j5.hod`, which failed with `IFF boundary read error: failed to fill whole buffer`) open normally. Truncated or corrupt files still report an error.
* **Textures named after PSD layers are grouped correctly**: exports such as `J5_EXPORT.psd[5]` / `[6]` no longer show up as separate one-texture groups. On load they are named from the material slot that uses them (`J5_EXPORT_DIFF` / `J5_EXPORT_GLOW`) and group together. The **Auto-Fix** button does the same.
* **Glow texture binding is no longer lost on load**: textures without a role suffix in their name (like the glow layer above) used to be dropped from the material's glow slot while loading, and a save would then write the material without it. The file's own slot binding is now kept.

## Reverse Engineering Milestones
* Top-level IFF may carry trailing garbage after the final `FORM INFO`; the game ignores it.
* Texture names in HODs from some exporters are PSD layer selectors with no role; the role lives in the material's STAT slot order, not in the name.
