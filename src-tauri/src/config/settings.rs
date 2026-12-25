use std::path::Path;

use serde::{Deserialize, Serialize};

use super::paths;

fn default_true() -> bool {
    true
}

fn default_on_launch_action() -> String {
    "hide".to_string()
}

fn default_max_concurrent() -> u32 {
    4
}

fn default_gamescope_mode() -> String {
    "fullscreen".to_string()
}

fn default_server() -> String {
    "global".to_string()
}

fn default_cn_game_dir() -> String {
    paths::default_cn_game_dir().to_string_lossy().to_string()
}

fn default_gamescope_upscaler() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AppSettings {
    pub game_dir: String,
    #[serde(default = "default_cn_game_dir")]
    pub game_cn_official_dir: String,
    pub download_dir: String,
    pub proton_dir: String,
    #[serde(default)]
    pub proton_prefix_dir: String,
    pub language: String,
    #[serde(default = "default_server")]
    pub server: String,
    #[serde(default = "default_server")]
    pub content_source: String,
    pub installed_version: String,
    #[serde(default)]
    pub cn_installed_version: String,
    #[serde(default)]
    pub use_gamemode: bool,
    /// What GameMode's toggle runs in front of the game, arguments allowed.
    /// Empty means `gamemoderun`. A place for a wrapper of one's own — say, a
    /// script that pins the game to the V-Cache CCD and swaps the scheduler
    /// before handing over to gamemoderun (issue #38).
    #[serde(default)]
    pub gamemode_command: String,
    #[serde(default)]
    pub use_mangohud: bool,
    #[serde(default = "default_true")]
    pub use_native_vulkan: bool,
    #[serde(default = "default_true")]
    pub use_wayland: bool,
    // Off by default: a no-op under the native Vulkan renderer and a known
    // source of sporadic in-game crashes when DXVK is in play (issue #21).
    #[serde(default)]
    pub use_dxvk_async: bool,
    #[serde(default = "default_on_launch_action")]
    pub on_launch_action: String,
    #[serde(default)]
    pub disable_fsync: bool,
    #[serde(default)]
    pub disable_esync: bool,
    #[serde(default)]
    #[specta(type = f64)]
    pub download_speed_limit: u64,
    #[serde(default = "default_max_concurrent")]
    pub download_max_concurrent: u32,
    /// Keep the machine awake (no auto-suspend, no idle blanking) while a
    /// transfer runs. On by default: a laptop that dozes off mid-download
    /// resumes with a stalled connection, and nobody asks for that.
    #[serde(default = "default_true")]
    pub inhibit_sleep_on_download: bool,
    #[serde(default)]
    pub use_canonical_hole: bool,
    /// Route controllers through Proton's SDL input backend instead of its
    /// hidraw one. On by default: outside Steam there is no Steam Input to
    /// translate a raw HID pad into an XInput one, so hidraw leaves
    /// XInput-only games with no controller at all (issue #32).
    #[serde(default = "default_true")]
    pub use_sdl_input: bool,
    #[serde(default)]
    pub custom_env_vars: String,
    #[serde(default)]
    pub custom_launch_args: String,
    #[serde(default)]
    pub autostart_initialized: bool,
    #[serde(default)]
    pub use_prime_offload: bool,
    #[serde(default)]
    pub use_discord_rpc: bool,
    /// Run the game inside the gamescope micro-compositor.
    #[serde(default)]
    pub use_gamescope: bool,
    /// gamescope window mode: "fullscreen" | "borderless" | "windowed".
    #[serde(default = "default_gamescope_mode")]
    pub gamescope_mode: String,
    /// Game render resolution as "WIDTHxHEIGHT", empty = native.
    #[serde(default)]
    pub gamescope_render_res: String,
    /// gamescope output resolution as "WIDTHxHEIGHT", empty = auto.
    #[serde(default)]
    pub gamescope_output_res: String,
    /// Nested refresh rate / FPS cap for gamescope, 0 = off.
    #[serde(default)]
    pub gamescope_fps_limit: u32,
    /// Upscaler: "auto" | "fsr" | "nis" | "integer" | "stretch".
    #[serde(default = "default_gamescope_upscaler")]
    pub gamescope_upscaler: String,
    /// Enable HDR output in gamescope (--hdr-enabled).
    #[serde(default)]
    pub gamescope_hdr: bool,
    /// Extra raw arguments appended to the gamescope invocation.
    #[serde(default)]
    pub gamescope_extra_args: String,
    /// macOS only: where the Wine build that runs the game lives. Accepts the
    /// `wine`/`wine64` binary itself, an install root holding `bin/wine`, or
    /// a WineHQ-style `.app` bundle. Empty means the launcher's most recent
    /// own install — see `game::launcher::macos::resolve_wine`.
    #[serde(default)]
    pub macos_wine_dir: String,
    /// macOS only: tell Rosetta to advertise AVX support to the translated
    /// x86-64 code, which it hides unless asked; the game's binaries and
    /// DXMT expect it. Harmless on an Intel Mac, which runs the game without
    /// Rosetta at all.
    #[serde(default = "default_true")]
    pub macos_advertise_avx: bool,
    /// macOS only: Metal's built-in performance overlay (MTL_HUD_ENABLED),
    /// the local equivalent of MangoHud.
    #[serde(default)]
    pub macos_metal_hud: bool,
    /// macOS only: pass `-vulkan` and let the game drive its own Vulkan
    /// renderer through winevulkan/MoltenVK, instead of `-force-d3d11` and
    /// DXMT. Off by default: the game's Vulkan renderer does not draw a
    /// frame over MoltenVK (a white screen, per Endfield_FineWine's report), and
    /// DXMT is the path DXMT-equipped builds are tuned for. Kept as a switch
    /// for the day MoltenVK catches up, and for telling a DXMT bug from a
    /// game bug.
    #[serde(default)]
    pub macos_native_vulkan: bool,
    /// Windows only: start the game elevated (UAC prompt) right away instead
    /// of waiting for `CreateProcess` to fail with ERROR_ELEVATION_REQUIRED.
    /// Some anti-cheat drivers need it; most installs do not.
    #[serde(default)]
    pub windows_run_as_admin: bool,
    /// Windows only: pass `-vulkan` so the game drives its own Vulkan renderer
    /// instead of Direct3D 11 — the path every Linux session runs on. The
    /// official launcher never enables it on Windows, so it is off by default
    /// and offered as an experiment. A modded launch ignores it: 3DMigoto
    /// hooks D3D11 only.
    #[serde(default)]
    pub windows_use_vulkan: bool,
    /// Windows only: register the game as "High performance" on the Graphics
    /// settings page, so a hybrid-graphics laptop runs it on the dedicated
    /// GPU. The Windows counterpart of `use_prime_offload`.
    #[serde(default)]
    pub windows_prefer_dgpu: bool,
    /// Windows only: "Optimizations for windowed games" on the game's entry —
    /// flip-model presentation for windowed and borderless modes (Windows 11
    /// 22H2 and later).
    #[serde(default)]
    pub windows_windowed_optimizations: bool,
    /// Windows only: switch to the High performance power plan for the length
    /// of a session and put the previous one back afterwards.
    #[serde(default)]
    pub windows_high_perf_power: bool,
    /// Windows only: start the game in the above-normal priority class.
    #[serde(default)]
    pub windows_high_priority: bool,
    /// Run the game through the vkBasalt post-processing layer (sharpening,
    /// colour correction, ReShade-format effects). Native Vulkan, so unlike
    /// the 3DMigoto path it costs nothing extra in renderer terms.
    #[serde(default)]
    pub use_vkbasalt: bool,
    /// Linux only: PROTON_DLSS_UPGRADE — swap the DLSS libraries the game
    /// ships for the newer ones in the NVIDIA driver, the way the NVIDIA App's
    /// "DLSS override" does on Windows. Gets the game the current DLSS 4
    /// model without waiting for a patch. Needs an NVIDIA driver that
    /// carries them (570 and later).
    #[serde(default)]
    pub dlss_upgrade: bool,
    /// Linux only: PROTON_DLSS_INDICATOR — the driver's on-screen DLSS
    /// status overlay, the one way to see the upscaler really is running.
    #[serde(default)]
    pub dlss_indicator: bool,
    /// Linux only: DXVK_NVAPI_VKREFLEX — dxvk-nvapi's Vulkan Reflex layer, so
    /// the game's Reflex setting works on the native Vulkan renderer too.
    /// Ignored by Proton builds without the layer.
    #[serde(default)]
    pub use_vk_reflex: bool,
    /// Show the "play with mods" action: the game then starts on its D3D11
    /// path with the `d3d11.dll` proxy (3DMigoto/EFMI) loaded. Off by default —
    /// it costs frames and the game is anti-cheat protected, so it is opt-in.
    #[serde(default)]
    pub mods_enabled: bool,
    /// Accumulated in-game time in seconds.
    #[serde(default)]
    #[specta(type = f64)]
    pub total_playtime_secs: u64,
    /// Unix timestamp (seconds) of the last game launch, 0 = never.
    #[serde(default)]
    #[specta(type = f64)]
    pub last_played: u64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            game_dir: paths::default_game_dir().to_string_lossy().to_string(),
            game_cn_official_dir: default_cn_game_dir(),
            download_dir: paths::default_download_dir().to_string_lossy().to_string(),
            proton_dir: paths::default_proton_dir().to_string_lossy().to_string(),
            proton_prefix_dir: paths::default_proton_prefix_dir()
                .to_string_lossy()
                .to_string(),
            language: "en-us".to_string(),
            server: default_server(),
            content_source: default_server(),
            installed_version: String::new(),
            cn_installed_version: String::new(),
            use_gamemode: false,
            gamemode_command: String::new(),
            use_mangohud: false,
            use_native_vulkan: true,
            use_wayland: true,
            use_dxvk_async: false,
            on_launch_action: "hide".to_string(),
            disable_fsync: false,
            disable_esync: false,
            download_speed_limit: 0,
            download_max_concurrent: 4,
            inhibit_sleep_on_download: true,
            use_canonical_hole: false,
            use_sdl_input: true,
            custom_env_vars: String::new(),
            custom_launch_args: String::new(),
            autostart_initialized: false,
            use_prime_offload: false,
            use_discord_rpc: false,
            use_gamescope: false,
            gamescope_mode: default_gamescope_mode(),
            gamescope_render_res: String::new(),
            gamescope_output_res: String::new(),
            gamescope_fps_limit: 0,
            gamescope_upscaler: default_gamescope_upscaler(),
            gamescope_hdr: false,
            gamescope_extra_args: String::new(),
            macos_wine_dir: String::new(),
            macos_advertise_avx: true,
            macos_metal_hud: false,
            macos_native_vulkan: false,
            windows_run_as_admin: false,
            windows_use_vulkan: false,
            windows_prefer_dgpu: false,
            windows_windowed_optimizations: false,
            windows_high_perf_power: false,
            windows_high_priority: false,
            use_vkbasalt: false,
            dlss_upgrade: false,
            dlss_indicator: false,
            use_vk_reflex: false,
            mods_enabled: false,
            total_playtime_secs: 0,
            last_played: 0,
        }
    }
}

impl AppSettings {
    pub fn is_cn(&self) -> bool {
        self.server == "cn"
    }

    pub fn normalize_game_dirs(&mut self) {
        if self.game_dir.trim().is_empty() {
            self.game_dir = paths::default_game_dir().to_string_lossy().into_owned();
        }
        if self.game_cn_official_dir.trim().is_empty() {
            self.game_cn_official_dir = default_cn_game_dir();
        }
    }

    pub fn active_game_dir(&self) -> String {
        if self.is_cn() {
            self.game_cn_official_dir.clone()
        } else {
            self.game_dir.clone()
        }
    }

    pub fn uses_default_download_dir(&self) -> bool {
        self.download_dir.trim().is_empty()
            || Path::new(&self.download_dir) == Path::new(&self.game_dir).join("_download")
    }

    pub fn active_download_dir(&self) -> String {
        if self.uses_default_download_dir() {
            Path::new(&self.active_game_dir())
                .join("_download")
                .to_string_lossy()
                .into_owned()
        } else {
            self.download_dir.clone()
        }
    }

    pub fn active_installed_version(&self) -> &str {
        if self.is_cn() {
            &self.cn_installed_version
        } else {
            &self.installed_version
        }
    }

    pub fn set_active_installed_version(&mut self, version: String) {
        if self.is_cn() {
            self.cn_installed_version = version;
        } else {
            self.installed_version = version;
        }
    }

    pub fn set_active_game_dir(&mut self, path: String) {
        if self.is_cn() {
            self.game_cn_official_dir = path;
        } else {
            self.game_dir = path;
        }
    }

    pub fn load() -> Self {
        let path = paths::settings_path();
        if !path.exists() {
            return Self::default();
        }
        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                crate::logging::warn(format!("settings: cannot read {}: {}", path.display(), e));
                return Self::default();
            }
        };
        match serde_json::from_str::<Self>(&content) {
            Ok(mut settings) => {
                settings.normalize_game_dirs();
                settings
            }
            Err(e) => {
                // A corrupt settings file (half-written by a crash, hand-edited
                // badly) used to silently reset everything, which turned an
                // installed game back into "Install". Keep the broken file
                // around for the user instead of overwriting it on the next
                // save, and say so in the log.
                let backup = path.with_extension("json.corrupt");
                let _ = std::fs::rename(&path, &backup);
                crate::logging::error(format!(
                    "settings: {} is not valid JSON ({}); moved to {} and using defaults",
                    path.display(),
                    e,
                    backup.display()
                ));
                Self::default()
            }
        }
    }

    /// Write atomically: serialise to a sibling temp file, then rename over the
    /// real one. A crash or power loss mid-write leaves the previous file
    /// intact rather than a truncated one that `load` would reject.
    pub fn save(&self) -> Result<(), crate::error::AppError> {
        let path = paths::settings_path();
        let dir = path.parent().unwrap();
        std::fs::create_dir_all(dir)?;
        let content = serde_json::to_string_pretty(self)?;
        Ok(crate::util::write_atomic(&path, content.as_bytes())?)
    }

    /// Persist without blocking the async runtime thread. Use this from
    /// `#[tauri::command]` handlers; `save()` is for genuinely sync contexts
    /// (app setup, or code already inside `spawn_blocking`).
    pub async fn save_async(&self) -> Result<(), crate::error::AppError> {
        let settings = self.clone();
        tokio::task::spawn_blocking(move || settings.save())
            .await
            .map_err(|e| crate::error::AppError::Api(format!("settings save task failed: {}", e)))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_active_paths_and_versions_per_server() {
        let mut s = AppSettings::default();
        s.game_dir = "/games/global".into();
        s.download_dir = "/games/global/_download".into();
        s.installed_version = "1.6.1".into();
        s.cn_installed_version = "1.6.0".into();

        assert_eq!(s.active_game_dir(), "/games/global");
        assert_eq!(
            Path::new(&s.active_download_dir()),
            Path::new("/games/global/_download")
        );
        assert_eq!(s.active_installed_version(), "1.6.1");

        // CN with optional game_cn_official_dir unset falls back to default CN dir
        s.server = "cn".into();
        let expected_cn_default = paths::default_cn_game_dir().to_string_lossy().to_string();
        assert_eq!(s.game_cn_official_dir, expected_cn_default);
        s.game_cn_official_dir.clear();
        s.normalize_game_dirs();
        assert_eq!(s.active_game_dir(), expected_cn_default);
        assert_eq!(
            s.active_download_dir(),
            std::path::Path::new(&expected_cn_default)
                .join("_download")
                .to_string_lossy()
        );
        assert_eq!(s.active_installed_version(), "1.6.0");

        // CN with explicit game_cn_official_dir uses it
        s.game_cn_official_dir = "/games/cn".into();
        assert_eq!(s.active_game_dir(), "/games/cn");
        assert_eq!(
            Path::new(&s.active_download_dir()),
            Path::new("/games/cn/_download")
        );

        s.download_dir = "/custom/cache".into();
        assert_eq!(s.active_download_dir(), "/custom/cache");
    }
}
