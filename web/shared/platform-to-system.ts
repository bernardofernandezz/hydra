import type { EmulatorSystem } from "@types";

/**
 * The emulator system of a platform name (LaunchBox's, "Nintendo Wii U", or
 * a console's own). Same rules as the desktop app's `platform_to_system`
 * (`crates/hydra-core/src/emulation.rs`): the Switch 2, the original Xbox and
 * the Xbox One are none of them.
 */
export const platformToSystem = (
  platform?: string | null
): EmulatorSystem | null => {
  if (!platform) return null;
  const p = platform.toLowerCase();
  if (/playstation\s*portable|\bpsp\b/.test(p)) return "psp";
  if (/playstation\s*vita|\bvita\b|\bpsvita\b/.test(p)) return "vita";
  if (/playstation\s*4|\bps4\b/.test(p)) return "ps4";
  if (/playstation\s*3|\bps3\b/.test(p)) return "ps3";
  if (/playstation\s*2|\bps2\b/.test(p)) return "ps2";
  if (/playstation(?!\s*(?:[5-9]|vita))|\bps1\b|\bpsx\b/.test(p)) return "ps1";
  if (/game\s*cube/.test(p)) return "dolphin";
  if (/xbox\s*360|\bx360\b/.test(p)) return "xbox360";
  if (/\b3ds\b/.test(p)) return "3ds";
  const rest = p.trim().replace(/^nintendo\s+/, "");
  if (rest === "wii") return "dolphin";
  if (rest === "ds" || rest === "nds") return "nds";
  if (rest === "switch") return "switch";
  if (/^wii\s*u$/.test(rest)) return "wiiu";
  return null;
};
