use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerConfig {
    pub id: &'static str,
    pub api_base: &'static str,
    pub game_appcode: &'static str,
    pub channel: &'static str,
    pub sub_channel: &'static str,
    pub launcher_appcode: &'static str,
    pub launcher_channel: &'static str,
    pub launcher_sub_channel: &'static str,
    /// Fixed language for web content API (`None` = use user's locale).
    pub content_language: Option<&'static str>,
}

pub const GLOBAL_SERVER: ServerConfig = ServerConfig {
    id: "global",
    api_base: "https://launcher.gryphline.com/api",
    game_appcode: "YDUTE5gscDZ229CW",
    channel: "6",
    sub_channel: "9999",
    launcher_appcode: "TiaytKBUIEdoEwRT",
    launcher_channel: "6",
    launcher_sub_channel: "6",
    content_language: None,
};

pub const CN_SERVER: ServerConfig = ServerConfig {
    id: "cn",
    api_base: "https://launcher.hypergryph.com/api",
    game_appcode: "6LL0KJuqHBVz33WK",
    channel: "1",
    sub_channel: "1",
    launcher_appcode: "abYeZZ16BPluCFyT",
    launcher_channel: "1",
    launcher_sub_channel: "1",
    content_language: Some("zh-cn"),
};

pub fn server_config(server: &str) -> &'static ServerConfig {
    match server {
        "cn" => &CN_SERVER,
        _ => &GLOBAL_SERVER,
    }
}

/// XOR-subtract key used to decrypt the per-file resource index manifests
/// (`index_main.json` / `index_initial.json`). Recovered by reversing the
/// official launcher.
pub const RESOURCE_INDEX_KEY: &[u8] = b"Assets/Beyond/DynamicAssets/Gameplay/UI/Fonts/";

/// VFS game assets live under this subdirectory of the game install. The
/// resource index `name` fields are relative to it (they start with `VFS/`).
pub const STREAMING_ASSETS_SUBDIR: &str = "Endfield_Data/StreamingAssets";

/// Timeout for small metadata requests (game version check, launcher content,
/// resource index, Proton release listings, ZIP central-directory reads).
/// These should always return quickly; if they don't, the server or network
/// is unreachable and we should fail fast instead of hanging the UI forever.
pub const API_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Large file downloads have no total time limit — a multi-GB transfer can
/// legitimately take a long time — but must not go this long without the
/// server even starting to respond before we give up on it.
pub const DOWNLOAD_STALL_TIMEOUT: Duration = Duration::from_secs(30);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_global_and_cn_server_configs() {
        let g = server_config("global");
        assert_eq!(g.api_base, "https://launcher.gryphline.com/api");
        assert_eq!(g.game_appcode, "YDUTE5gscDZ229CW");
        assert_eq!((g.channel, g.sub_channel), ("6", "9999"));
        assert_eq!(g.launcher_appcode, "TiaytKBUIEdoEwRT");
        assert_eq!((g.launcher_channel, g.launcher_sub_channel), ("6", "6"));
        assert_eq!(g.content_language, None);

        let cn = server_config("cn");
        assert_eq!(cn.api_base, "https://launcher.hypergryph.com/api");
        assert_eq!(cn.game_appcode, "6LL0KJuqHBVz33WK");
        assert_eq!((cn.channel, cn.sub_channel), ("1", "1"));
        assert_eq!(cn.launcher_appcode, "abYeZZ16BPluCFyT");
        assert_eq!((cn.launcher_channel, cn.launcher_sub_channel), ("1", "1"));
        assert_eq!(cn.content_language, Some("zh-cn"));

        assert_eq!(server_config("unknown"), g);
    }
}
