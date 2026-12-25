//! Linux: the game is a Windows executable, run through Proton inside a
//! prefix the launcher owns.

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{
    parse_custom_env_vars, shell_escape, to_wine_path, GameProcess, LaunchedGame,
    INJECT_TIMEOUT_SECS,
};
use crate::config::paths;
use crate::config::settings::AppSettings;
use crate::error::AppError;
use crate::game::gryphlink::Starter;

/// Resolve the Proton prefix (STEAM_COMPAT_DATA_PATH) directory.
///
/// Historically the prefix lived at `<game_dir>/_proton`, which breaks when the
/// game is installed on an NTFS partition (Proton cannot create the Unix
/// symlinks it needs). We now keep it under the launcher data directory by
/// default, while still honouring an existing in-game-dir prefix so current
/// installs keep working.
pub fn resolve_prefix_dir(settings: &AppSettings, game_path: &Path) -> PathBuf {
    let legacy = game_path.join("_proton");
    if legacy.join("pfx").exists() {
        return legacy;
    }
    if !settings.proton_prefix_dir.trim().is_empty() {
        return Path::new(settings.proton_prefix_dir.trim()).join("endfield");
    }
    paths::default_proton_prefix_dir().join("endfield")
}

/// Shared preamble for anything run inside the game's Proton prefix: exports
/// every configured env var. Used by the game launch and the prefix tools
/// (winecfg etc.) so both see the exact same environment.
fn build_env_script(settings: &AppSettings, compat_data: &Path, with_mods: bool) -> String {
    let mut script = String::new();

    // Unset Python vars that break Proton's bundled Python
    script.push_str("unset PYTHONHOME PYTHONPATH\n");

    // Standard env vars
    script.push_str(&format!(
        "export PROTON_USE_WINEALSA=1\n\
         export UMU_USE_STEAM=1\n\
         export STEAM_COMPAT_CLIENT_INSTALL_PATH={}\n\
         export STEAM_COMPAT_DATA_PATH={}\n\
         export PROTON_USE_WINED3D=0\n",
        shell_escape(&settings.proton_dir),
        shell_escape(&compat_data.to_string_lossy()),
    ));

    if settings.use_dxvk_async {
        script.push_str("export DXVK_ASYNC=1\n");
    }

    if settings.use_wayland {
        script.push_str("export PROTON_ENABLE_WAYLAND=1\n");
    }

    if settings.disable_fsync {
        script.push_str("export PROTON_NO_FSYNC=1\n");
    }
    if settings.disable_esync {
        script.push_str("export PROTON_NO_ESYNC=1\n");
    }

    // Enable ntsync if the kernel device is present. Proton picks it over
    // fsync/esync when this is set, giving better sync primitive performance.
    if Path::new("/dev/ntsync").exists() {
        script.push_str("export PROTON_ENABLE_NTSYNC=1\n");
    }

    if settings.use_canonical_hole {
        script.push_str("export WINE_CANONICAL_HOLE='skip_volatile_check'\n");
    }

    // Gamepads. Proton's default input path hands a known controller to the
    // game as a raw HID device, which is right under Steam — Steam Input turns
    // it into an XInput pad — and useless here, where there is no Steam: an
    // XInput-only game then sees nothing at all, while the DualShock's
    // touchpad still moves the mouse through the kernel driver (issue #32).
    // PROTON_PREFER_SDL switches winebus to its SDL backend, which presents
    // every controller SDL knows as an XInput-compatible one.
    if settings.use_sdl_input {
        script.push_str("export PROTON_PREFER_SDL=1\n");
    }

    // Hybrid graphics: render on the dedicated GPU (PRIME offload). The NV
    // vars are ignored on non-NVIDIA systems, DRI_PRIME covers AMD/Intel.
    if settings.use_prime_offload {
        script.push_str(
            "export DRI_PRIME=1\n\
             export __NV_PRIME_RENDER_OFFLOAD=1\n\
             export __VK_LAYER_NV_optimus=NVIDIA_only\n\
             export __GLX_VENDOR_LIBRARY_NAME=nvidia\n",
        );
    }

    // `dxgi` is where ReShade installs itself, and `n,b` falls back to the
    // builtin when no native DLL is there, so listing it costs nothing when it
    // is not. Placed before the user's own variables so a hand-written
    // WINEDLLOVERRIDES still overrides it.
    let mut dll_overrides: Vec<&str> = Vec::new();
    if with_mods {
        dll_overrides.push("dxgi=n,b");
    }
    // OptiScaler is the same kind of proxy: `winmm.dll` next to the game,
    // which Wine ignores in favour of its builtin unless told otherwise. It
    // hooks the NGX loader rather than D3D11, so it rides along with a normal
    // Vulkan launch — presence in the game directory is the switch.
    let active_dir = settings.active_game_dir();
    if crate::game::optiscaler::is_installed(Path::new(&active_dir)) {
        dll_overrides.push("winmm=n,b");
    }
    if !dll_overrides.is_empty() {
        script.push_str(&format!(
            "export WINEDLLOVERRIDES='{}'\n",
            dll_overrides.join(";")
        ));
    }

    // NVIDIA: the driver-side DLSS knobs Proton exposes. All of them are
    // no-ops without the driver, so they are not gated on it here.
    if settings.dlss_upgrade {
        script.push_str("export PROTON_DLSS_UPGRADE=1\n");
    }
    if settings.dlss_indicator {
        script.push_str("export PROTON_DLSS_INDICATOR=1\n");
    }
    if settings.use_vk_reflex {
        script.push_str("export DXVK_NVAPI_VKREFLEX=1\n");
    }

    // vkBasalt hooks the native Vulkan renderer, so it is orthogonal to the
    // mods path and applies to an ordinary launch too.
    if settings.use_vkbasalt {
        script.push_str("export ENABLE_VKBASALT=1\n");
    }

    // Custom env vars (KEY=VALUE per line)
    for (key, value) in parse_custom_env_vars(&settings.custom_env_vars) {
        script.push_str(&format!("export {}={}\n", key, shell_escape(value)));
    }

    script
}

/// Translate the gamescope settings into a command-line argument string.
/// Returns None when the resolution strings are unparsable garbage is fine —
/// unknown values are simply skipped, gamescope falls back to its defaults.
fn build_gamescope_args(settings: &AppSettings) -> String {
    let mut args: Vec<String> = Vec::new();

    match settings.gamescope_mode.as_str() {
        "borderless" => args.push("-b".into()),
        "windowed" => {}
        _ => args.push("-f".into()),
    }

    let parse_res = |s: &str| -> Option<(u32, u32)> {
        let lower = s.trim().to_lowercase();
        let (w, h) = lower.split_once('x')?;
        match (w.trim().parse::<u32>(), h.trim().parse::<u32>()) {
            (Ok(w), Ok(h)) if w > 0 && h > 0 => Some((w, h)),
            _ => None,
        }
    };

    if let Some((w, h)) = parse_res(&settings.gamescope_render_res) {
        args.push(format!("-w {} -h {}", w, h));
    }
    if let Some((w, h)) = parse_res(&settings.gamescope_output_res) {
        args.push(format!("-W {} -H {}", w, h));
    }

    if settings.gamescope_fps_limit > 0 {
        args.push(format!("-r {}", settings.gamescope_fps_limit));
    }

    match settings.gamescope_upscaler.as_str() {
        "fsr" => args.push("-F fsr".into()),
        "nis" => args.push("-F nis".into()),
        "integer" => args.push("-S integer".into()),
        "stretch" => args.push("-S stretch".into()),
        _ => {}
    }

    if settings.gamescope_hdr {
        args.push("--hdr-enabled".into());
    }

    // MangoHud's Vulkan layer misbehaves inside gamescope; the supported way
    // is gamescope's own --mangoapp overlay, so route the toggle through it.
    if settings.use_mangohud {
        args.push("--mangoapp".into());
    }

    let extra = settings.gamescope_extra_args.trim();
    if !extra.is_empty() {
        args.push(extra.to_string());
    }

    args.join(" ")
}

/// Start the game. `with_mods` swaps the native Vulkan renderer for the D3D11
/// path and injects 3DMigoto — see `crate::game::mods`. `starter` puts
/// GRYPHLINK's `Games.exe` in as the game's parent — see
/// `crate::game::gryphlink`.
pub fn launch_game(
    settings: &AppSettings,
    with_mods: bool,
    starter: Option<&Starter>,
) -> Result<LaunchedGame, AppError> {
    let active_dir = settings.active_game_dir();
    let game_path = Path::new(&active_dir);
    let exe_path = game_path.join("Endfield.exe");

    if !exe_path.exists() {
        return Err(AppError::GameNotFound(format!(
            "Executable not found: {}",
            exe_path.display()
        )));
    }

    let proton_path = Path::new(&settings.proton_dir).join("proton");
    if !proton_path.exists() {
        return Err(AppError::ProtonNotFound(format!(
            "Proton not found at: {}",
            proton_path.display()
        )));
    }

    let wine_path = to_wine_path(&exe_path);
    let injection = with_mods
        .then(|| crate::game::mods::prepare_injection(game_path))
        .transpose()?;

    let compat_data = resolve_prefix_dir(settings, game_path);
    std::fs::create_dir_all(&compat_data)?;

    let log_path = paths::launch_log_path();
    std::fs::create_dir_all(log_path.parent().unwrap())?;

    let mut script = build_env_script(settings, &compat_data, with_mods);

    // cd into game directory
    script.push_str(&format!("cd {}\n", shell_escape(&game_path.to_string_lossy())));

    // Build the launch command with optional wrappers
    let proton_escaped = shell_escape(&proton_path.to_string_lossy());
    let log_escaped = shell_escape(&log_path.to_string_lossy());
    script.push_str(&format!(": > {}\n", log_escaped));
    if let Some(inj) = &injection {
        let proton_dir = proton_path.parent().unwrap_or(Path::new("/"));
        let wine = ["files", "dist"]
            .iter()
            .map(|d| proton_dir.join(d).join("bin").join("wine"))
            .find(|w| w.is_file())
            .unwrap_or_else(|| proton_dir.join("files/bin/wine"));
        script.push_str(&format!(
            "(for i in $(seq {ticks}); do for c in $(grep -lsxF -e steam.exe -e {game} /proc/[0-9]*/comm); do \
             e=${{c%comm}}environ; grep -qsFxz \"WINEPREFIX=$STEAM_COMPAT_DATA_PATH/pfx/\" \"$e\" \
             && mapfile -d '' -t vars < \"$e\" \
             && exec env -i \"${{vars[@]}}\" {wine} {exe} {injector} {dll} {game} {secs}; \
             done; sleep 0.1; done) >> {log} 2>&1 &\n",
            ticks = INJECT_TIMEOUT_SECS * 10,
            game = crate::game::mods::GAME_PROCESS,
            wine = shell_escape(&wine.to_string_lossy()),
            exe = shell_escape(&to_wine_path(&inj.exe)),
            injector = shell_escape(&to_wine_path(&inj.injector)),
            dll = shell_escape(&to_wine_path(&inj.dll)),
            secs = INJECT_TIMEOUT_SECS,
            log = log_escaped,
        ));
    }
    let wine_escaped = shell_escape(&wine_path);

    let mut launch_cmd = String::new();
    if settings.use_gamemode {
        // Deliberately unquoted, like the custom launch arguments: the user's
        // own command line, arguments and all.
        let gamemode = settings.gamemode_command.trim();
        launch_cmd.push_str(if gamemode.is_empty() {
            "gamemoderun"
        } else {
            gamemode
        });
        launch_cmd.push(' ');
    }
    if settings.use_gamescope {
        // gamescope hosts the game in its own compositor; MangoHud is folded
        // into it via --mangoapp (see build_gamescope_args), not the wrapper.
        let gs_args = build_gamescope_args(settings);
        if gs_args.is_empty() {
            launch_cmd.push_str("gamescope -- ");
        } else {
            launch_cmd.push_str(&format!("gamescope {} -- ", gs_args));
        }
    } else if settings.use_mangohud {
        launch_cmd.push_str("mangohud ");
    }
    launch_cmd.push_str(&format!("{} run ", proton_escaped));
    if let Some(starter) = starter {
        launch_cmd.push_str(&format!(
            "{} {} ",
            shell_escape(&to_wine_path(&starter.shim)),
            shell_escape(&to_wine_path(&starter.starter))
        ));
    }
    launch_cmd.push_str(&wine_escaped);

    // 3DMigoto hooks D3D11 only, and a bare launch still comes up on Vulkan.
    if with_mods {
        launch_cmd.push_str(" -force-d3d11");
    } else if settings.use_native_vulkan {
        launch_cmd.push_str(" -vulkan");
    }

    // Custom launch args
    if !settings.custom_launch_args.is_empty() {
        launch_cmd.push(' ');
        launch_cmd.push_str(&settings.custom_launch_args);
    }

    // Redirect output to log file
    script.push_str(&format!("exec {} >> {} 2>&1\n", launch_cmd, log_escaped));

    let mut cmd = Command::new("bash");
    cmd.arg("-c").arg(&script);

    // When packaged as an AppImage, keep the bundle's older bundled libraries
    // out of Proton/Wine and their child processes — they must use the host's
    // system libraries (same root cause as issue #19's tar/xz failure).
    crate::util::strip_appimage_libs(&mut cmd);

    // Detach into a new process group so closing the launcher (or the
    // launcher hiding/closing tray) does not propagate signals to the game.
    cmd.process_group(0);

    let child = cmd
        .spawn()
        .map_err(|e| AppError::GameNotFound(format!("Failed to launch: {}", e)))?;

    Ok(LaunchedGame {
        process: GameProcess::Child(child),
        log_path,
        on_exit: None,
    })
}

/// Shut down the prefix's wineserver (and with it every wine process of the
/// prefix, winedevice included). `force` escalates the signal it sends its
/// clients from SIGINT to SIGKILL, for processes too wedged to act on the
/// polite one.
///
/// This is the only reliable way to reap a wine session. `killpg` reaches
/// what the launch script started, but wineserver puts itself in a session of
/// its own (`setsid`), so a game process that outlived its wine loader —
/// after a crash, typically — is reparented out of our process group and
/// survives the group kill. Two reports come from that: the stop button
/// leaving `Endfield.exe` running (issue #33), and the same leftovers piling
/// up across crashed sessions until the X server refuses new connections
/// ("Maximum number of clients reached") and the next launch freezes on the
/// intro logo.
///
/// Inside the Flatpak the stakes are higher still: a surviving wineserver
/// keeps the old sandbox instance alive, and the next launch finds it through
/// the shared /run/user socket but cannot open its fsync shared memory — that
/// lives in the dead instance's private /dev/shm — so wine exits 1 before
/// loading anything, with no output.
///
/// Call after the game session ends, never while it may still be running.
pub fn shutdown_wineserver(settings: &AppSettings, force: bool) {
    let wineserver = Path::new(&settings.proton_dir).join("files/bin/wineserver");
    if !wineserver.exists() {
        return;
    }
    let active_dir = settings.active_game_dir();
    let prefix = resolve_prefix_dir(settings, Path::new(&active_dir)).join("pfx");
    if !prefix.exists() {
        return;
    }
    let _ = Command::new(wineserver)
        .arg(if force { "-k9" } else { "-k" })
        .env("WINEPREFIX", &prefix)
        .status();
}

/// Run a Wine tool (winecfg, regedit, ...) inside the game's Proton prefix
/// with the exact environment the game itself gets. Fire-and-forget: the tool
/// opens its own window and the user closes it when done.
pub fn run_prefix_tool(settings: &AppSettings, tool: &str) -> Result<(), AppError> {
    let active_dir = settings.active_game_dir();
    let game_path = Path::new(&active_dir);

    let proton_path = Path::new(&settings.proton_dir).join("proton");
    if !proton_path.exists() {
        return Err(AppError::ProtonNotFound(format!(
            "Proton not found at: {}",
            proton_path.display()
        )));
    }

    let compat_data = resolve_prefix_dir(settings, game_path);
    std::fs::create_dir_all(&compat_data)?;

    let mut script = build_env_script(settings, &compat_data, false);
    script.push_str(&format!(
        "exec {} run {} > /dev/null 2>&1\n",
        shell_escape(&proton_path.to_string_lossy()),
        shell_escape(tool)
    ));

    let mut cmd = Command::new("bash");
    cmd.arg("-c").arg(&script);
    crate::util::strip_appimage_libs(&mut cmd);
    cmd.process_group(0);
    cmd.spawn()
        .map_err(|e| AppError::Api(format!("Failed to run {}: {}", tool, e)))?;
    Ok(())
}

/// Ask the game to shut down: the whole process group (bash -> proton ->
/// game) gets a SIGTERM.
pub fn request_stop(pid: u32) {
    unsafe {
        libc::killpg(pid as i32, libc::SIGTERM);
    }
}

/// Kill the process group outright, for when the polite request was ignored.
pub fn force_stop(pid: u32) {
    unsafe {
        libc::killpg(pid as i32, libc::SIGKILL);
    }
}
