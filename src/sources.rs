use crate::url::OSU_DIRECT_URL_TEMPLATE;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
pub enum DownloadSourceType {
    #[default]
    Default,
    OsuDirect,
    OsuApiV2, // lazor! only
    SayoApi,
    ChimuApi,
    Custom(DownloadSource),
}

impl fmt::Display for DownloadSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DownloadSourceType::OsuDirect => write!(f, "OsuDirect"),
            DownloadSourceType::OsuApiV2 => write!(f, "OsuApiV2"),
            DownloadSourceType::SayoApi => write!(f, "SayoApi"),
            DownloadSourceType::ChimuApi => write!(f, "ChimuApi"),
            DownloadSourceType::Custom(_) => write!(f, "Custom"),
            DownloadSourceType::Default => write!(f, "Default"),
        }
    }
}

impl From<i32> for DownloadSourceType {
    fn from(i: i32) -> Self {
        match i {
            0 => DownloadSourceType::OsuDirect,
            1 => DownloadSourceType::OsuApiV2,
            2 => DownloadSourceType::SayoApi,
            3 => DownloadSourceType::ChimuApi,
            _ => DownloadSourceType::Default,
        }
    }
}

impl From<&str> for DownloadSourceType {
    /// 兼容旧调用方的宽松转换。未知名称会回退为 [`DownloadSourceType::Default`]。
    ///
    /// 新代码应使用 [`DownloadSourceType::from_name`]，以便区分未知来源与默认来源。
    fn from(s: &str) -> Self {
        DownloadSourceType::from_name(s).unwrap_or(DownloadSourceType::Default)
    }
}

impl From<String> for DownloadSourceType {
    fn from(s: String) -> Self {
        DownloadSourceType::from(s.as_str())
    }
}

impl DownloadSourceType {
    /// 严格解析下载源名称；只接受与枚举变体同名的大小写敏感字符串。
    ///
    /// 未知名称返回 `None`。`Default` 是合法名称，映射为与 `SayoApi` 相同的配置。
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "Default" => Some(DownloadSourceType::Default),
            "OsuDirect" => Some(DownloadSourceType::OsuDirect),
            "OsuApiV2" => Some(DownloadSourceType::OsuApiV2),
            "SayoApi" => Some(DownloadSourceType::SayoApi),
            "ChimuApi" => Some(DownloadSourceType::ChimuApi),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct DownloadSource {
    pub id: u32,
    pub name: String,
    pub owner: String,
    pub site: String,
    pub description: String,
    pub base_url: String,
    pub referer: String,
    pub limit_pre_minute: u32,
    pub limit_threads: u32,
    pub timeout: u32,
    pub support_range: bool,
    pub requires_osu_credentials: bool,
    pub requires_basic_auth: bool,
    pub requires_oauth_token: bool,
}

impl From<DownloadSourceType> for DownloadSource {
    fn from(t: DownloadSourceType) -> Self {
        match t {
            DownloadSourceType::OsuDirect => DownloadSource::osu_direct(),
            DownloadSourceType::OsuApiV2 => DownloadSource::osu_apiv2(),
            DownloadSourceType::SayoApi => DownloadSource::sayo_api(),
            DownloadSourceType::ChimuApi => DownloadSource::chimu_api(),
            DownloadSourceType::Custom(s) => s,
            _ => DownloadSource::default(),
        }
    }
}

impl Default for DownloadSource {
    fn default() -> Self {
        Self::sayo_api()
    }
}

impl DownloadSource {
    pub fn osu_direct() -> Self {
        DownloadSource {
            id: 0,
            name: "osu! direct".to_string(),
            owner: "osu! <https://osu.ppy.sh/u/2>".to_string(),
            site: "https://osu.ppy.sh/".to_string(),
            description: "directly download from osu! servers.\r\nLogin required.".to_string(),
            base_url: OSU_DIRECT_URL_TEMPLATE.to_string(),
            referer: "https://osu.ppy.sh/beatmapsets/".to_string(),
            limit_pre_minute: 60,
            limit_threads: 1,
            timeout: 5000,
            support_range: true,
            requires_osu_credentials: true,
            requires_basic_auth: false,
            requires_oauth_token: false,
        }
    }

    pub fn osu_apiv2() -> Self {
        DownloadSource {
            id: 1,
            name: "osu! apiv2".to_string(),
            owner: "osu! <https://osu.ppy.sh/u/2>".to_string(),
            site: "https://osu.ppy.sh/".to_string(),
            description: "official map download source.\r\nIn order to download maps you need to login using osu! cookies.\r\nInstructions: https://streamable.com/lhlr3d \r\nIf you still need help join discord and read pinned message in #cm-help.\r\nhttps://discord.gg/N854wYZ".to_string(),
            base_url: "https://osu.ppy.sh/beatmapsets/{}/download".to_string(),
            referer: "https://osu.ppy.sh/beatmapsets/".to_string(),
            limit_pre_minute: 60,
            limit_threads: 1,
            timeout: 5000,
            support_range: true,
            requires_osu_credentials: true,
            requires_basic_auth: true,
            requires_oauth_token: false,
        }
    }

    pub fn sayo_api() -> Self {
        DownloadSource {
            id: 2,
            name: "sayo! api".to_string(),
            owner: "sayobot <https://github.com/SoulDee/>".to_string(),
            site: "https://osu.sayobot.cn/".to_string(),
            description: "download from sayo! mirror servers.\r\nNo login required.".to_string(),
            base_url: "https://txy1.sayobot.cn/beatmaps/download/full/{}?server=auto".to_string(),
            referer: "https://osu.sayobot.cn/".to_string(),
            limit_pre_minute: 120,
            limit_threads: 3,
            timeout: 5000,
            support_range: true,
            requires_osu_credentials: false,
            requires_basic_auth: false,
            requires_oauth_token: false,
        }
    }

    pub fn chimu_api() -> Self {
        DownloadSource {
            id: 3,
            name: "chimu! api".to_string(),
            owner: "Chimu <>".to_string(),
            site: "https://chimu.moe/".to_string(),
            description: "download from chimu! mirror servers.\r\nNo login required.".to_string(),
            base_url: "https://catboy.best/d/{}".to_string(), // beatmap_id
            referer: "https://catboy.best/search".to_string(),
            limit_pre_minute: 120,
            limit_threads: 3,
            timeout: 5000,
            support_range: true,
            requires_osu_credentials: false,
            requires_basic_auth: false,
            requires_oauth_token: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_name_accepts_every_variant_and_rejects_unknown() {
        assert_eq!(
            DownloadSourceType::from_name("OsuDirect"),
            Some(DownloadSourceType::OsuDirect)
        );
        assert_eq!(
            DownloadSourceType::from_name("OsuApiV2"),
            Some(DownloadSourceType::OsuApiV2)
        );
        assert_eq!(
            DownloadSourceType::from_name("SayoApi"),
            Some(DownloadSourceType::SayoApi)
        );
        assert_eq!(
            DownloadSourceType::from_name("ChimuApi"),
            Some(DownloadSourceType::ChimuApi)
        );
        assert_eq!(
            DownloadSourceType::from_name("Default"),
            Some(DownloadSourceType::Default)
        );
        for unknown in ["", "sayoapi", "SAYOAPI", "OsuDirect ", "unknown"] {
            assert_eq!(DownloadSourceType::from_name(unknown), None, "{unknown}");
        }
    }

    #[test]
    fn lossy_from_str_remains_compatible() {
        assert_eq!(
            DownloadSourceType::from("unknown"),
            DownloadSourceType::Default
        );
        assert_eq!(
            DownloadSourceType::from("ChimuApi".to_string()),
            DownloadSourceType::ChimuApi
        );
    }

    #[test]
    fn default_source_is_identical_to_sayo_api() {
        assert_eq!(DownloadSource::default(), DownloadSource::sayo_api());
        assert!(DownloadSource::default().support_range);
    }

    #[test]
    fn each_named_source_maps_to_its_own_config() {
        assert_eq!(
            DownloadSource::from(DownloadSourceType::OsuDirect).id,
            DownloadSource::osu_direct().id
        );
        assert_eq!(
            DownloadSource::from(DownloadSourceType::OsuApiV2).id,
            DownloadSource::osu_apiv2().id
        );
        assert_eq!(
            DownloadSource::from(DownloadSourceType::ChimuApi).id,
            DownloadSource::chimu_api().id
        );
        assert_eq!(
            DownloadSource::from(DownloadSourceType::SayoApi),
            DownloadSource::sayo_api()
        );
    }
}
