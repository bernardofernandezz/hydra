//! The emulators Hydra knows: their binaries, systems and labels, the
//! platforms' systems and RetroArch platforms, and the RetroArch cores.

/// The emulator systems, in the settings grid's order.
pub const SYSTEMS: [&str; 12] = [
    "ps1", "ps2", "ps3", "ps4", "psp", "vita", "dolphin", "wiiu", "nds", "3ds", "switch", "xbox360",
];

#[derive(Debug)]
pub struct KnownBinary {
    pub system: &'static str,
    pub binary: &'static str,
    pub display_name: &'static str,
    pub linux_names: &'static [&'static str],
    pub windows_names: &'static [&'static str],
    pub macos_bundle_names: &'static [&'static str],
    pub flatpak_ids: &'static [&'static str],
    pub version_flags: &'static [&'static str],
    /// The platforms ("win32", "linux", "darwin") whose version probe is off.
    pub version_probe_disabled: &'static [&'static str],
    /// The platforms ("win32", "linux", "darwin") the emulator has no build
    /// for: the system is hidden there and its games don't launch.
    pub unsupported_platforms: &'static [&'static str],
    pub rom_extensions: &'static [&'static str],
    pub rom_directory_markers: &'static [&'static str],
}

pub static KNOWN_BINARIES: [KnownBinary; 12] = [
    KnownBinary {
        system: "ps1",
        binary: "duckstation",
        display_name: "DuckStation",
        linux_names: &[
            "duckstation-qt",
            "duckstation-nogui",
            "duckstation",
            "DuckStation",
        ],
        windows_names: &[
            "duckstation-qt-x64-ReleaseLTCG.exe",
            "duckstation-qt.exe",
            "duckstation-nogui.exe",
        ],
        macos_bundle_names: &["DuckStation.app"],
        flatpak_ids: &["org.duckstation.DuckStation"],
        version_flags: &["-version"],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[
            ".cue", ".bin", ".iso", ".chd", ".pbp", ".img", ".sub", ".ccd", ".mds", ".mdf", ".ecm",
            ".m3u",
        ],
        rom_directory_markers: &[],
    },
    KnownBinary {
        system: "ps2",
        binary: "pcsx2",
        display_name: "PCSX2",
        linux_names: &["pcsx2-qt", "pcsx2", "PCSX2"],
        windows_names: &["pcsx2-qt.exe", "pcsx2-qtx64-avx2.exe", "pcsx2.exe"],
        macos_bundle_names: &["PCSX2.app"],
        flatpak_ids: &["net.pcsx2.PCSX2"],
        version_flags: &["-version"],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[
            ".iso", ".chd", ".cso", ".zso", ".gz", ".nrg", ".cue", ".bin", ".mds", ".mdf", ".m3u",
        ],
        rom_directory_markers: &[],
    },
    KnownBinary {
        system: "ps3",
        binary: "rpcs3",
        display_name: "RPCS3",
        linux_names: &["rpcs3", "RPCS3"],
        windows_names: &["rpcs3.exe"],
        macos_bundle_names: &["RPCS3.app"],
        flatpak_ids: &["net.rpcs3.RPCS3"],
        version_flags: &["--version"],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[".iso", ".pkg", ".elf", ".self"],
        rom_directory_markers: &["PS3_GAME", "ps3_game"],
    },
    // shadPS4's Qt launcher (the SDL core sits in its `core` folder, see
    // `crate::shadps4`). It has no version flag: the version comes from
    // the install's record or the emulator log (`detect::emulator_version`).
    // PS4 games are folder dumps, found by `scan` itself.
    KnownBinary {
        system: "ps4",
        binary: "shadps4",
        display_name: "shadPS4",
        linux_names: &["shadPS4QtLauncher-qt.AppImage"],
        windows_names: &["shadPS4QtLauncher.exe"],
        macos_bundle_names: &[],
        flatpak_ids: &[],
        version_flags: &[],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[],
        rom_directory_markers: &[],
    },
    KnownBinary {
        system: "psp",
        binary: "ppsspp",
        display_name: "PPSSPP",
        linux_names: &["PPSSPPSDL", "ppsspp"],
        windows_names: &["PPSSPPWindows64.exe", "PPSSPPWindowsARM64.exe"],
        macos_bundle_names: &["PPSSPP.app", "PPSSPPSDL.app"],
        flatpak_ids: &["org.ppsspp.PPSSPP"],
        version_flags: &["--version"],
        version_probe_disabled: &["win32"],
        unsupported_platforms: &[],
        rom_extensions: &[".iso", ".cso", ".chd", ".pbp"],
        rom_directory_markers: &["PSP_GAME", "psp_game"],
    },
    // Vita3K installs a game before it runs it: a .vpk or a dumped game
    // folder (`sce_sys` beside `eboot.bin`) given on the command line is
    // installed, then booted. Its firmware is the user's own.
    KnownBinary {
        system: "vita",
        binary: "vita3k",
        display_name: "Vita3K",
        linux_names: &["Vita3K", "vita3k"],
        windows_names: &["Vita3K.exe"],
        macos_bundle_names: &["Vita3K.app"],
        flatpak_ids: &[],
        version_flags: &["--version"],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[".vpk"],
        rom_directory_markers: &["sce_sys"],
    },
    KnownBinary {
        system: "dolphin",
        binary: "dolphin",
        display_name: "Dolphin",
        // `dolphin` is KDE's file manager on Linux.
        linux_names: &["dolphin-emu", "dolphin-emu-qt2"],
        windows_names: &["Dolphin.exe"],
        macos_bundle_names: &["Dolphin.app"],
        flatpak_ids: &["org.DolphinEmu.dolphin-emu"],
        version_flags: &["--version"],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[
            ".iso", ".gcm", ".bin", ".rvz", ".wia", ".gcz", ".ciso", ".tgc", ".wbfs", ".wad",
        ],
        rom_directory_markers: &[],
    },
    // Cemu: Wii U disc images, archives, homebrew and a loose title's
    // `code/*.rpx`. Encrypted images need the user's own keys.
    KnownBinary {
        system: "wiiu",
        binary: "cemu",
        display_name: "Cemu",
        linux_names: &["Cemu", "cemu"],
        windows_names: &["Cemu.exe"],
        macos_bundle_names: &["Cemu.app"],
        flatpak_ids: &["info.cemu.Cemu"],
        version_flags: &["--version"],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[".wua", ".wud", ".wux", ".wuhb", ".rpx"],
        rom_directory_markers: &[],
    },
    KnownBinary {
        system: "nds",
        binary: "melonds",
        display_name: "melonDS",
        linux_names: &["melonDS"],
        windows_names: &["melonDS.exe"],
        macos_bundle_names: &["melonDS.app"],
        flatpak_ids: &["net.kuribo64.melonDS"],
        // melonDS has no version flag
        version_flags: &[],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[".nds", ".srl", ".dsi", ".ids"],
        rom_directory_markers: &[],
    },
    // Azahar (Citra's successor). A .cia is installed rather than booted,
    // so it isn't a ROM here.
    KnownBinary {
        system: "3ds",
        binary: "azahar",
        display_name: "Azahar",
        linux_names: &["azahar"],
        windows_names: &["azahar.exe"],
        macos_bundle_names: &["Azahar.app"],
        flatpak_ids: &["org.azahar_emu.Azahar"],
        version_flags: &["--version"],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[".3ds", ".cci", ".cxi", ".3dsx", ".zcci", ".zcxi", ".z3dsx"],
        rom_directory_markers: &[],
    },
    // Ryubing's Ryujinx: its builds keep the Ryujinx name. `Ryujinx.sh`
    // sets the runtime's environment before it starts the binary. Games
    // need the user's own keys and firmware.
    KnownBinary {
        system: "switch",
        binary: "ryujinx",
        display_name: "Ryujinx",
        linux_names: &["Ryujinx.sh", "Ryujinx", "ryujinx"],
        windows_names: &["Ryujinx.exe"],
        macos_bundle_names: &["Ryujinx.app"],
        flatpak_ids: &["app.ryujinx.Ryujinx", "io.github.ryubing.Ryujinx"],
        // Ryujinx has no version flag
        version_flags: &[],
        version_probe_disabled: &[],
        unsupported_platforms: &[],
        rom_extensions: &[".xci", ".nsp", ".nro"],
        rom_directory_markers: &[],
    },
    // Xenia Canary: Windows only here (its Linux build is experimental and
    // Hydra runs no emulator through Wine).
    KnownBinary {
        system: "xbox360",
        binary: "xenia",
        display_name: "Xenia Canary",
        linux_names: &[],
        windows_names: &["xenia_canary.exe"],
        macos_bundle_names: &[],
        flatpak_ids: &[],
        // Xenia has no version flag
        version_flags: &[],
        version_probe_disabled: &[],
        unsupported_platforms: &["linux", "darwin"],
        rom_extensions: &[".iso", ".xex", ".zar"],
        rom_directory_markers: &[],
    },
];

/// RetroArch, for detection.
pub static RETROARCH: KnownBinary = KnownBinary {
    system: "retroarch",
    binary: "retroarch",
    display_name: "RetroArch",
    linux_names: &["retroarch", "RetroArch"],
    windows_names: &["retroarch.exe"],
    macos_bundle_names: &["RetroArch.app"],
    flatpak_ids: &["org.libretro.RetroArch"],
    version_flags: &["--version"],
    version_probe_disabled: &[],
    unsupported_platforms: &[],
    rom_extensions: &[],
    rom_directory_markers: &[],
};

pub fn known_binary(system: &str) -> Option<&'static KnownBinary> {
    KNOWN_BINARIES.iter().find(|b| b.system == system)
}

/// This platform's name: "win32", "linux" or "darwin".
pub fn current_platform() -> &'static str {
    if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    }
}

/// Whether the emulator has a build for the platform.
pub fn is_supported_on(binary: &KnownBinary, platform: &str) -> bool {
    !binary.unsupported_platforms.contains(&platform)
}

/// Whether the system's emulator runs here (an unknown system doesn't).
pub fn is_system_supported(system: &str) -> bool {
    known_binary(system).is_some_and(|b| is_supported_on(b, current_platform()))
}

/// The systems whose emulator runs here, in the settings grid's order.
pub fn supported_systems() -> impl Iterator<Item = &'static str> {
    SYSTEMS.into_iter().filter(|s| is_system_supported(s))
}

pub fn systems_for_binary(binary: &str) -> Vec<&'static str> {
    KNOWN_BINARIES
        .iter()
        .filter(|b| b.binary == binary)
        .map(|b| b.system)
        .collect()
}

/// A binary's display name.
pub fn binary_label(binary: &str) -> &'static str {
    match binary {
        "duckstation" => "DuckStation",
        "pcsx2" => "PCSX2",
        "rpcs3" => "RPCS3",
        "shadps4" => "shadPS4",
        "ppsspp" => "PPSSPP",
        "dolphin" => "Dolphin",
        "vita3k" => "Vita3K",
        "cemu" => "Cemu",
        "melonds" => "melonDS",
        "azahar" => "Azahar",
        "ryujinx" => "Ryujinx",
        "xenia" => "Xenia Canary",
        _ => "RetroArch",
    }
}

/// A system's display name.
pub fn system_label(system: &str) -> &'static str {
    match system {
        "ps1" => "PlayStation 1",
        "ps2" => "PlayStation 2",
        "ps3" => "PlayStation 3",
        "ps4" => "PlayStation 4",
        "psp" => "PlayStation Portable",
        "vita" => "PlayStation Vita",
        "dolphin" => "GameCube & Wii",
        "wiiu" => "Wii U",
        "nds" => "Nintendo DS",
        "3ds" => "Nintendo 3DS",
        "switch" => "Nintendo Switch",
        "xbox360" => "Xbox 360",
        _ => "RetroArch",
    }
}

/// A platform's system and RetroArch platform: one copy, in hydra-core, for
/// the crates below this one too.
pub use hydra_core::emulation::{platform_to_retroarch_platform, platform_to_system};

/// The platforms RetroArch runs.
pub const RETROARCH_PLATFORMS: [&str; 6] = ["nes", "snes", "n64", "gb", "gbc", "gba"];

/// A RetroArch platform's display name.
pub fn retroarch_platform_label(platform: &str) -> &'static str {
    match platform {
        "nes" => "NES",
        "snes" => "SNES",
        "n64" => "N64",
        "gb" => "GB",
        "gbc" => "GBC",
        _ => "GBA",
    }
}

/// A platform's ROM extensions.
pub fn platform_rom_extensions(platform: &str) -> &'static [&'static str] {
    match platform {
        "nes" => &[".nes", ".fds"],
        "snes" => &[".sfc", ".smc"],
        "n64" => &[".n64", ".z64", ".v64"],
        "gb" => &[".gb"],
        "gbc" => &[".gbc"],
        "gba" => &[".gba"],
        _ => &[],
    }
}

pub const RETROARCH_ARCHIVE_EXTENSIONS: [&str; 2] = [".zip", ".7z"];

#[derive(Debug)]
pub struct RetroArchCore {
    pub name: &'static str,
    pub display_name: &'static str,
    pub buildbot_name: &'static str,
    pub platforms: &'static [&'static str],
}

/// The RetroArch cores Hydra manages.
pub static RETROARCH_CORES: [RetroArchCore; 5] = [
    RetroArchCore {
        name: "fceumm",
        display_name: "FCEUmm",
        buildbot_name: "fceumm",
        platforms: &["nes"],
    },
    RetroArchCore {
        name: "snes9x",
        display_name: "Snes9x",
        buildbot_name: "snes9x",
        platforms: &["snes"],
    },
    RetroArchCore {
        name: "mupen64plus_next",
        display_name: "Mupen64Plus-Next",
        buildbot_name: "mupen64plus_next",
        platforms: &["n64"],
    },
    RetroArchCore {
        name: "gambatte",
        display_name: "Gambatte",
        buildbot_name: "gambatte",
        platforms: &["gb", "gbc"],
    },
    RetroArchCore {
        name: "mgba",
        display_name: "mGBA",
        buildbot_name: "mgba",
        platforms: &["gba"],
    },
];

/// The core that runs a platform.
pub fn platform_to_core(platform: &str) -> Option<&'static str> {
    Some(match platform {
        "nes" => "fceumm",
        "snes" => "snes9x",
        "n64" => "mupen64plus_next",
        "gb" | "gbc" => "gambatte",
        "gba" => "mgba",
        _ => return None,
    })
}

/// A platform's LaunchBox name.
pub fn platform_to_launchbox_name(platform: &str) -> &'static str {
    match platform {
        "nes" => "Nintendo Entertainment System",
        "snes" => "Super Nintendo Entertainment System",
        "n64" => "Nintendo 64",
        "gb" => "Nintendo Game Boy",
        "gbc" => "Nintendo Game Boy Color",
        _ => "Nintendo Game Boy Advance",
    }
}

/// The RetroArch platform of a file, by its extension.
pub fn extension_to_platform(file_name: &str) -> Option<&'static str> {
    let lower = file_name.to_lowercase();
    RETROARCH_PLATFORMS.into_iter().find(|p| {
        platform_rom_extensions(p)
            .iter()
            .any(|ext| lower.ends_with(ext))
    })
}

/// Whether a game is `target`'s (a system, or "retroarch"): a LaunchBox
/// game of one of its platforms.
pub fn is_classics_game_for(platform: Option<&str>, shop: &str, target: &str) -> bool {
    if shop != "launchbox" {
        return false;
    }
    if target == "retroarch" {
        return platform_to_retroarch_platform(platform).is_some();
    }
    platform_to_system(platform) == Some(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_has_one_emulator_and_labels() {
        assert_eq!(SYSTEMS.len(), KNOWN_BINARIES.len());
        for (system, binary) in SYSTEMS.iter().zip(&KNOWN_BINARIES) {
            assert_eq!(*system, binary.system, "the grid keeps the table's order");
            assert_eq!(known_binary(system).map(|b| b.binary), Some(binary.binary));
            assert_eq!(systems_for_binary(binary.binary), vec![*system]);
            assert_ne!(system_label(system), "RetroArch", "{system}");
            assert_eq!(binary_label(binary.binary), binary.display_name);
        }
    }

    #[test]
    fn executables_and_extensions_are_well_formed() {
        for binary in &KNOWN_BINARIES {
            let name = binary.binary;
            assert!(
                binary.windows_names.iter().all(|n| n.ends_with(".exe")),
                "{name}"
            );
            assert!(
                binary
                    .macos_bundle_names
                    .iter()
                    .all(|n| n.ends_with(".app")),
                "{name}"
            );
            assert!(
                binary
                    .rom_extensions
                    .iter()
                    .all(|e| e.starts_with('.') && *e == e.to_lowercase()),
                "{name}"
            );
            // `launch::flatpak_launch` runs only reverse-DNS ids
            assert!(
                binary
                    .flatpak_ids
                    .iter()
                    .all(|id| id.split('.').count() >= 3),
                "{name}"
            );
            for platform in binary.unsupported_platforms {
                assert!(["win32", "linux", "darwin"].contains(platform), "{name}");
            }
            // an emulator Hydra looks for here has a name to look for
            if is_supported_on(binary, "linux") {
                assert!(!binary.linux_names.is_empty(), "{name}");
            }
            if is_supported_on(binary, "win32") {
                assert!(!binary.windows_names.is_empty(), "{name}");
            }
        }
    }

    #[test]
    fn xenia_runs_on_windows_only() {
        let xenia = known_binary("xbox360").unwrap();
        assert!(is_supported_on(xenia, "win32"));
        assert!(!is_supported_on(xenia, "linux"));
        assert!(!is_supported_on(xenia, "darwin"));
        for system in ["vita", "wiiu", "nds", "3ds", "switch"] {
            let binary = known_binary(system).unwrap();
            for platform in ["win32", "linux", "darwin"] {
                assert!(is_supported_on(binary, platform), "{system} on {platform}");
            }
        }
        assert_eq!(
            supported_systems().any(|s| s == "xbox360"),
            cfg!(windows),
            "Xbox 360 is listed on Windows only"
        );
        assert!(!is_system_supported("retroarch"));
    }

    #[test]
    fn new_rom_extensions_are_not_retroarch_roms() {
        for system in ["vita", "wiiu", "nds", "3ds", "switch", "xbox360"] {
            for ext in known_binary(system).unwrap().rom_extensions {
                assert_eq!(extension_to_platform(&format!("game{ext}")), None, "{ext}");
            }
        }
        assert_eq!(extension_to_platform("game.gba"), Some("gba"));
    }

    #[test]
    fn launchbox_platforms_reach_their_emulator() {
        let cases = [
            ("Nintendo 3DS", "azahar"),
            ("Nintendo DS", "melonds"),
            ("Nintendo Wii U", "cemu"),
            ("Sony Playstation Vita", "vita3k"),
            ("Microsoft Xbox 360", "xenia"),
            ("Nintendo Switch", "ryujinx"),
        ];
        for (platform, binary) in cases {
            let system = platform_to_system(Some(platform)).unwrap();
            assert_eq!(known_binary(system).map(|b| b.binary), Some(binary));
            assert!(is_classics_game_for(Some(platform), "launchbox", system));
            assert!(!is_classics_game_for(
                Some(platform),
                "launchbox",
                "retroarch"
            ));
            assert!(!is_classics_game_for(Some(platform), "steam", system));
        }
    }
}
