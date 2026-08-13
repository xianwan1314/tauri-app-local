#[derive(Clone, Copy)]
pub enum PatcherFamily {
    Ksud,
    WinPatch,
    Magisk,
}

#[derive(Clone, Copy)]
pub struct PatcherPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub executable_relative_path: &'static str,
    pub apk_relative_path: &'static str,
    pub family: PatcherFamily,
    pub supports_spoof: bool,
}

pub const PATCHERS: [PatcherPreset; 8] = [
    PatcherPreset {
        id: "kernelsu",
        name: "KernelSU",
        executable_relative_path: "KernelSU/ksud.exe",
        apk_relative_path: "KernelSU/KernelSU_v3.2.5_32525-release.apk",
        family: PatcherFamily::Ksud,
        supports_spoof: false,
    },
    PatcherPreset {
        id: "kernelsu-next",
        name: "KernelSU Next",
        executable_relative_path: "KernelSU_Next/ksud.exe",
        apk_relative_path: "KernelSU_Next/KernelSU_Next_v3.3.0_33214-release.apk",
        family: PatcherFamily::Ksud,
        supports_spoof: false,
    },
    PatcherPreset {
        id: "sukisu",
        name: "SukiSU",
        executable_relative_path: "SukiSU/ksud.exe",
        apk_relative_path: "SukiSU/SukiSU_v4.1.3_40796-release.apk",
        family: PatcherFamily::Ksud,
        supports_spoof: true,
    },
    PatcherPreset {
        id: "resukisu",
        name: "ReSukiSU",
        executable_relative_path: "ReSukiSU/ksud.exe",
        apk_relative_path: "ReSukiSU/ReSukiSU_v4.1.0_35056-universal-release.apk",
        family: PatcherFamily::Ksud,
        supports_spoof: false,
    },
    PatcherPreset {
        id: "apatch",
        name: "APatch",
        executable_relative_path: "APatch/apatch-winpatch.exe",
        apk_relative_path: "APatch/APatch_11224_9a63e0f_HEAD-release-signed.apk",
        family: PatcherFamily::WinPatch,
        supports_spoof: false,
    },
    PatcherPreset {
        id: "folkpatch",
        name: "FolkPatch",
        executable_relative_path: "FolkPatch/folkpatch-winpatch.exe",
        apk_relative_path: "FolkPatch/FolkPatch_115015_5.0_on_main-release.apk",
        family: PatcherFamily::WinPatch,
        supports_spoof: false,
    },
    PatcherPreset {
        id: "magisk",
        name: "Magisk",
        executable_relative_path: "magisk/boot-patcher.exe",
        apk_relative_path: "magisk/Magisk-v30.7.apk",
        family: PatcherFamily::Magisk,
        supports_spoof: false,
    },
    PatcherPreset {
        id: "magisk-alpha",
        name: "Magisk Alpha",
        executable_relative_path: "magisk_Alpha/boot-patcher.exe",
        apk_relative_path: "magisk_Alpha/magisk_Alpha_v30.7.apk",
        family: PatcherFamily::Magisk,
        supports_spoof: false,
    },
];

pub fn find_patcher(patcher_id: &str) -> Option<PatcherPreset> {
    PATCHERS.iter().copied().find(|item| item.id == patcher_id)
}
