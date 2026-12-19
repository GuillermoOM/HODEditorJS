## What's Changed
* **HW2 Classic ships get a team-colour texture**: classic HODs keep their team-colour masks in the alpha channel of the diffuse (base colour) and glow (stripe colour) textures. A new **Generate _TEAM from diffuse/glow alpha** button in the material inspector builds a proper `_TEAM` texture from them for `ship` materials (R = base mask, G = stripe mask, transparent on plain hull) and binds it to the Team slot. The new texture is named after the diffuse texture so it groups with its DIFF/GLOW maps.
* **Engine glows of converted classic ships point out of the stern**: classic nozzles had no 180 degree turn, so glow meshes pointed into the hull once converted. Nozzles whose glow points to the bow now get the `(pi, 0, pi)` orientation retail HWRM files use (matches retail on 26 of 28 ships present in both games).
* **Team colour preview keeps the texture detail**: the Textured+Team and Shaded+Team modes now tint the diffuse like the classic ship shader instead of painting a flat colour over it.
* **Shaded viewport mode is no longer nearly black**: the lighting rig was tuned for old three.js light units, so surfaces facing away from the sun were close to black. Hemisphere ambient light and a rebalanced sun/fill make them readable.

## Reverse Engineering Milestones
* HW2 Classic team colours: `$diffuse` alpha is the base-colour mask and `$glow` alpha the stripe-colour mask (0 = team colour; painted pixels are 1, not 0). The classic tint is `(tex - 0.5) + (tex + 0.5) * team`, computed in gamma space.
* HW2 Classic ship HODs have no POOL chunk; all 562 HODs of the classic game load.
