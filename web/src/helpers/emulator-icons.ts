import type { EmulatorBinary } from "@types";

import duckstationIcon from "@renderer/assets/emulation/icons/duckstation.png";
import retroarchIcon from "@renderer/assets/emulation/icons/retroarch.png";
import pcsx2Icon from "@renderer/assets/emulation/icons/pcsx2.png";
import rpcs3Icon from "@renderer/assets/emulation/icons/rpcs3.png";
import shadps4Icon from "@renderer/assets/emulation/icons/shadps4.png";
import ppssppIcon from "@renderer/assets/emulation/icons/ppsspp.png";
import dolphinIcon from "@renderer/assets/emulation/icons/dolphin.png";
import vita3kIcon from "@renderer/assets/emulation/icons/vita3k.png";
import cemuIcon from "@renderer/assets/emulation/icons/cemu.png";
import melondsIcon from "@renderer/assets/emulation/icons/melonds.png";
import azaharIcon from "@renderer/assets/emulation/icons/azahar.png";
import ryujinxIcon from "@renderer/assets/emulation/icons/ryujinx.png";
import xeniaIcon from "@renderer/assets/emulation/icons/xenia.png";

export const EMULATOR_ICONS: Partial<Record<EmulatorBinary, string>> = {
  duckstation: duckstationIcon,
  pcsx2: pcsx2Icon,
  rpcs3: rpcs3Icon,
  shadps4: shadps4Icon,
  ppsspp: ppssppIcon,
  dolphin: dolphinIcon,
  vita3k: vita3kIcon,
  cemu: cemuIcon,
  melonds: melondsIcon,
  azahar: azaharIcon,
  ryujinx: ryujinxIcon,
  xenia: xeniaIcon,
};

export const RETROARCH_EMULATOR_ICON = retroarchIcon;
