//! Place les icônes à côté de l'horloge, hors du menu « ^ », sans manipulation de l'utilisateur.
//!
//! Windows 11 n'offre aucune fonction pour cela : on écrit « IsPromoted » dans ses réglages d'icônes (non
//! documenté), uniquement pour les icônes de BatteryTray et **seulement tant qu'aucun choix n'existe**. Une icône
//! que l'utilisateur a rangée dans « ^ » y reste.

use crate::system::wide;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::*;

const SETTINGS: &str = r"Control Panel\NotifyIconSettings";

/// Chemin enregistré par Windows : complet, ou commençant par l'identifiant d'un dossier connu.
pub fn is_ours(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(r"\programs\batterytrayrust\batterytray.exe")
}

/// Épingle les icônes encore sans réglage ; vrai si au moins une vient de l'être.
pub fn promote() -> bool {
    let mut changed = false;
    let root_name = wide(SETTINGS);
    unsafe {
        let mut root: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, root_name.as_ptr(), 0, KEY_READ, &mut root) != ERROR_SUCCESS {
            return false;
        }
        for index in 0..1024 {
            let mut name = [0u16; 128];
            let mut length = name.len() as u32;
            if RegEnumKeyExW(root, index, name.as_mut_ptr(), &mut length, null(), null_mut(), null_mut(), null_mut()) != ERROR_SUCCESS {
                break;
            }
            let (path_value, promoted) = (wide("ExecutablePath"), wide("IsPromoted"));
            let mut path = [0u16; 600];
            let mut size = size_of_val(&path) as u32;
            if RegGetValueW(root, name.as_ptr(), path_value.as_ptr(), RRF_RT_REG_SZ, null_mut(), path.as_mut_ptr().cast(), &mut size) != ERROR_SUCCESS {
                continue;
            }
            let text = String::from_utf16_lossy(&path[..(size as usize / 2).min(path.len())]);
            if !is_ours(text.trim_end_matches('\0')) {
                continue;
            }
            // un choix déjà enregistré (affichée ou masquée) n'est jamais modifié
            if RegGetValueW(root, name.as_ptr(), promoted.as_ptr(), RRF_RT_ANY, null_mut(), null_mut(), null_mut()) == ERROR_SUCCESS {
                continue;
            }
            let on: u32 = 1;
            let status = RegSetKeyValueW(root, name.as_ptr(), promoted.as_ptr(), REG_DWORD, (&on as *const u32).cast(), 4);
            changed |= status == ERROR_SUCCESS;
        }
        RegCloseKey(root);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_installed_program() {
        assert!(is_ours(r"D:\Exemple\Programs\BatteryTrayRust\BatteryTray.exe"));
        assert!(is_ours(r"{F1B32785-6FBA-4FCF-9D55-7B8E7F157091}\Programs\BatteryTrayRust\BatteryTray.exe"));
        assert!(!is_ours(r"D:\Exemple\Programs\BatteryTray\BatteryTray.exe"));
        assert!(!is_ours(r"C:\Windows\explorer.exe"));
    }
}
