import React, { useEffect, useState } from "react";
import { Stamp } from "lucide-react";
import { BADGE_EMBLEM_WARN_BELOW, type BadgePlacement } from "../badge_tool";

interface BadgeDialogProps {
  placement: BadgePlacement;
  defaultName: string;
  existingMaterialNames: string[];
  onProceed: (opts: { name: string; cutHole: boolean; allLods: boolean }) => void;
  onCancel: () => void;
}

/** Confirm step of the badge tool (design spec 3.3). Cancel returns to placement with the footprint kept. */
export const BadgeDialog: React.FC<BadgeDialogProps> = ({ placement, defaultName, existingMaterialNames, onProceed, onCancel }) => {
  const [name, setName] = useState(defaultName);
  const [cutHole, setCutHole] = useState(true);
  const [allLods, setAllLods] = useState(true);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        onCancel();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [onCancel]);

  const trimmed = name.trim();
  const clash = existingMaterialNames.some((n) => n.toLowerCase() === trimmed.toLowerCase());
  const row: React.CSSProperties = { display: "flex", alignItems: "center", gap: "10px", fontSize: "12px", cursor: "pointer", userSelect: "none" };

  return (
    <div
      style={{ position: "fixed", inset: 0, background: "rgba(0,0,0,0.6)", display: "flex", alignItems: "center", justifyContent: "center", zIndex: 9000, backdropFilter: "blur(3px)" }}
    >
      <div style={{ background: "var(--bg-secondary)", border: "1px solid var(--border-color)", borderRadius: "8px", padding: "18px 20px", width: "420px", display: "flex", flexDirection: "column", gap: "12px" }}>
        <div style={{ display: "flex", alignItems: "center", gap: "8px", color: "var(--accent-cyan)", fontWeight: 600, fontSize: "13px", textTransform: "uppercase", letterSpacing: "0.08em" }}>
          <Stamp size={16} /> Add badge here?
        </div>
        <div style={{ fontSize: "12px", color: "var(--text-muted)", lineHeight: 1.5 }}>
          Host: <span style={{ color: "var(--text-primary)", fontFamily: "var(--font-mono)" }}>{placement.host_label}</span>
          <br />
          Size: <span style={{ color: "var(--text-primary)", fontFamily: "var(--font-mono)" }}>{placement.size.toFixed(2)}</span> units
        </div>
        {placement.emblem !== undefined && (
          <div style={{ fontSize: "12px", color: placement.emblem < BADGE_EMBLEM_WARN_BELOW ? "#ffb454" : "#4ade80", lineHeight: 1.4 }}>
            Estimated emblem brightness here: ~{Math.round(placement.emblem * 100)}%
            {placement.emblem < BADGE_EMBLEM_WARN_BELOW &&
              " - the hull texture under the badge is dark, so the player emblem will look dark or black in game. Cancel and move the badge onto a lighter panel, or paint a light area into the diffuse texture."}
          </div>
        )}
        <label style={{ display: "flex", flexDirection: "column", gap: "4px", fontSize: "11px", color: "var(--text-muted)", textTransform: "uppercase" }}>
          Badge material name
          <input value={name} onChange={(e) => setName(e.target.value)} autoFocus style={{ fontFamily: "var(--font-mono)", fontSize: "12px" }} />
          {clash && <span style={{ color: "#ffb454", textTransform: "none" }}>A material with this name exists; a numeric suffix will be added.</span>}
        </label>
        <label style={row}>
          <input type="checkbox" checked={cutHole} onChange={(e) => setCutHole(e.target.checked)} style={{ width: "auto", height: "auto", margin: 0 }} />
          <span>Cut the hole in the hull (retail layout; off = overlay, may z-fight)</span>
        </label>
        <label style={row}>
          <input type="checkbox" checked={allLods} onChange={(e) => setAllLods(e.target.checked)} style={{ width: "auto", height: "auto", margin: 0 }} />
          <span>Add to every LOD of this mesh</span>
        </label>
        <div style={{ fontSize: "11px", color: "var(--text-muted)" }}>
          The badge copies the host material's textures and shows the player's emblem in the game. One undo step reverts it.
        </div>
        <div style={{ display: "flex", justifyContent: "flex-end", gap: "8px" }}>
          <button onClick={onCancel}>Cancel</button>
          <button className="primary" disabled={!trimmed} onClick={() => onProceed({ name: trimmed, cutHole, allLods })}>
            Add badge
          </button>
        </div>
      </div>
    </div>
  );
};
