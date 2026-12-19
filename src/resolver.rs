use async_trait::async_trait;
use vielpork::base::algorithms::generate_task_id;
use vielpork::base::enums::{AuthMethod, DownloadResource};
use vielpork::base::structs::ResolvedResource;
use vielpork::base::traits::ResourceResolver;

use crate::sources::{DownloadSource, DownloadSourceType};
use crate::url::form_url;

/// 下载谱面集时使用的解析器。
#[derive(Debug, Clone, Default)]
pub struct OsuBeatmapsetResolver {}

impl OsuBeatmapsetResolver {
    pub fn new() -> Self {
        Self {}
    }
}

/// 解析 beatmapset ID：只接受非零、无符号、纯 ASCII 数字的 `u32` 字符串。
///
/// 前导零可以接受（`"00123"` 解析为 `123`），空串、带 `+`/`-`、空白、溢出或 `0` 返回错误。
pub fn parse_beatmapset_id(raw: &str) -> Result<u32, &'static str> {
    if raw.is_empty() || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("Invalid beatmapset id");
    }
    let id: u32 = raw.parse().map_err(|_| "Invalid beatmapset id")?;
    if id == 0 {
        return Err("Invalid beatmapset id");
    }
    Ok(id)
}

fn missing(message: &'static str) -> vielpork::error::Error {
    vielpork::error::Error::from(message)
}

fn resolve_with_source(
    beatmapset_id: u32,
    download_source: &DownloadSource,
    username: Option<&str>,
    password: Option<&str>,
) -> vielpork::error::Result<ResolvedResource> {
    let base_url = &download_source.base_url;
    if download_source.requires_osu_credentials {
        let username = username.ok_or_else(|| missing("Missing username"))?;
        let password = password.ok_or_else(|| missing("Missing password"))?;
        if download_source.requires_basic_auth {
            let url =
                form_url(base_url, &beatmapset_id, "", "").map_err(|error| error.to_string())?;
            Ok(ResolvedResource {
                id: beatmapset_id,
                url,
                headers: vec![],
                auth: Some(AuthMethod::Basic {
                    username: username.to_string(),
                    password: password.to_string(),
                }),
            })
        } else {
            let hashed_password = format!("{:x}", md5::compute(password));
            let url = form_url(base_url, &beatmapset_id, username, &hashed_password)
                .map_err(|error| error.to_string())?;
            Ok(ResolvedResource {
                id: beatmapset_id,
                url,
                headers: vec![],
                auth: None,
            })
        }
    } else {
        let url = form_url(base_url, &beatmapset_id, "", "").map_err(|error| error.to_string())?;
        Ok(ResolvedResource {
            id: beatmapset_id,
            url,
            headers: vec![],
            auth: None,
        })
    }
}

fn resolve_from_fields(
    id: Option<&str>,
    source: Option<&str>,
    username: Option<&str>,
    password: Option<&str>,
) -> vielpork::error::Result<ResolvedResource> {
    let id = id.ok_or_else(|| missing("Missing beatmapset_id"))?;
    let beatmapset_id = parse_beatmapset_id(id).map_err(missing)?;
    let source = source.ok_or_else(|| missing("Missing source"))?;
    let source_type =
        DownloadSourceType::from_name(source).ok_or_else(|| unknown_source(source))?;
    let download_source = DownloadSource::from(source_type);
    resolve_with_source(beatmapset_id, &download_source, username, password)
}

fn unknown_source(source: &str) -> vielpork::error::Error {
    vielpork::error::Error::from(format!("Unknown download source: {source}"))
}

#[async_trait]
impl ResourceResolver for OsuBeatmapsetResolver {
    async fn resolve(
        &self,
        resource: &DownloadResource,
    ) -> vielpork::error::Result<ResolvedResource> {
        match resource {
            DownloadResource::Url(url) => Ok(ResolvedResource {
                id: generate_task_id(url),
                url: url.clone(),
                headers: vec![],
                auth: None,
            }),
            DownloadResource::Id(id) => {
                let beatmapset_id = parse_beatmapset_id(id).map_err(missing)?;
                let download_source = DownloadSource::from(DownloadSourceType::Default);
                resolve_with_source(beatmapset_id, &download_source, None, None)
            }
            DownloadResource::Params(params) => resolve_from_fields(
                params.first().map(String::as_str),
                params.get(1).map(String::as_str),
                params.get(2).map(String::as_str),
                params.get(3).map(String::as_str),
            ),
            DownloadResource::HashMap(hashmap) => resolve_from_fields(
                hashmap.get("beatmapset_id").map(String::as_str),
                hashmap.get("source").map(String::as_str),
                hashmap.get("username").map(String::as_str),
                hashmap.get("password").map(String::as_str),
            ),
            DownloadResource::Resolved(resolved) => Ok(resolved.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn params(values: &[&str]) -> DownloadResource {
        DownloadResource::Params(values.iter().map(|value| value.to_string()).collect())
    }

    fn map(entries: &[(&str, &str)]) -> DownloadResource {
        DownloadResource::HashMap(
            entries
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect::<HashMap<_, _>>(),
        )
    }

    #[test]
    fn parses_only_non_zero_ascii_u32_ids() {
        assert_eq!(parse_beatmapset_id("123").unwrap(), 123);
        assert_eq!(parse_beatmapset_id("00123").unwrap(), 123);
        assert_eq!(
            parse_beatmapset_id(&u32::MAX.to_string()).unwrap(),
            u32::MAX
        );
        for invalid in [
            "",
            "0",
            "000",
            "+1",
            "-1",
            " 1",
            "1 ",
            "1.0",
            "4294967296",
            "abc",
        ] {
            assert!(parse_beatmapset_id(invalid).is_err(), "{invalid:?}");
        }
    }

    #[tokio::test]
    async fn resolves_id_with_default_sayo_template() {
        let resolved = OsuBeatmapsetResolver::new()
            .resolve(&DownloadResource::Id("123".to_string()))
            .await
            .expect("valid id");
        assert_eq!(resolved.id, 123);
        assert_eq!(
            resolved.url,
            "https://txy1.sayobot.cn/beatmaps/download/full/123?server=auto"
        );
        assert!(resolved.auth.is_none());
        assert!(resolved.headers.is_empty());
    }

    #[tokio::test]
    async fn resolves_url_unchanged_with_generated_id() {
        let url = "https://example.invalid/map.zip?x=1";
        let resolved = OsuBeatmapsetResolver::new()
            .resolve(&DownloadResource::Url(url.to_string()))
            .await
            .expect("url resource always resolves");
        assert_eq!(resolved.id, generate_task_id(url));
        assert_eq!(resolved.url, url);
        assert!(resolved.auth.is_none());
    }

    #[tokio::test]
    async fn resolves_sayo_chimu_and_direct_params() {
        let resolver = OsuBeatmapsetResolver::new();
        let sayo = resolver
            .resolve(&params(&["123", "SayoApi"]))
            .await
            .expect("sayo");
        assert_eq!(
            sayo.url,
            "https://txy1.sayobot.cn/beatmaps/download/full/123?server=auto"
        );

        let chimu = resolver
            .resolve(&params(&["123", "ChimuApi"]))
            .await
            .expect("chimu");
        assert_eq!(chimu.url, "https://catboy.best/d/123");

        let direct = resolver
            .resolve(&params(&["123", "OsuDirect", "a&b c", "secret"]))
            .await
            .expect("direct");
        let md5 = format!("{:x}", md5::compute("secret"));
        assert_eq!(
            direct.url,
            format!("https://osu.ppy.sh/d/123?u=a%26b%20c&h={md5}&vv=2")
        );
        assert!(direct.auth.is_none());
    }

    #[tokio::test]
    async fn resolves_apiv2_with_basic_auth() {
        let resolved = OsuBeatmapsetResolver::new()
            .resolve(&params(&["123", "OsuApiV2", "user", "pass"]))
            .await
            .expect("apiv2");
        assert_eq!(resolved.url, "https://osu.ppy.sh/beatmapsets/123/download");
        assert_eq!(
            resolved.auth,
            Some(AuthMethod::Basic {
                username: "user".to_string(),
                password: "pass".to_string(),
            })
        );
    }

    #[tokio::test]
    async fn rejects_unknown_sources_instead_of_falling_back() {
        let resolver = OsuBeatmapsetResolver::new();
        for source in ["sayoapi", "SAYOAPI", "unknown", ""] {
            let error = resolver
                .resolve(&params(&["123", source]))
                .await
                .expect_err("unknown source must not resolve");
            assert!(
                error.to_string().contains("Unknown download source"),
                "{source:?} -> {error}"
            );
        }
    }

    #[tokio::test]
    async fn rejects_missing_or_invalid_params() {
        let resolver = OsuBeatmapsetResolver::new();
        let cases: Vec<(DownloadResource, &str)> = vec![
            (params(&[]), "Missing beatmapset_id"),
            (params(&["abc", "SayoApi"]), "Invalid beatmapset id"),
            (params(&["0", "SayoApi"]), "Invalid beatmapset id"),
            (params(&["123"]), "Missing source"),
            (params(&["123", "OsuDirect"]), "Missing username"),
            (params(&["123", "OsuDirect", "user"]), "Missing password"),
        ];
        for (resource, expected) in cases {
            let error = resolver.resolve(&resource).await.expect_err("must fail");
            assert!(
                error.to_string().contains(expected),
                "expected {expected:?}, got {error}"
            );
        }
    }

    #[tokio::test]
    async fn resolves_hashmap_equivalent_to_params() {
        let resolver = OsuBeatmapsetResolver::new();
        let from_params = resolver
            .resolve(&params(&["123", "OsuDirect", "user", "pass"]))
            .await
            .expect("params");
        let from_map = resolver
            .resolve(&map(&[
                ("beatmapset_id", "123"),
                ("source", "OsuDirect"),
                ("username", "user"),
                ("password", "pass"),
            ]))
            .await
            .expect("map");
        assert_eq!(from_map.url, from_params.url);
        assert_eq!(from_map.id, from_params.id);

        let missing_id = resolver
            .resolve(&map(&[("source", "SayoApi")]))
            .await
            .expect_err("missing id");
        assert!(missing_id.to_string().contains("Missing beatmapset_id"));

        let unknown = resolver
            .resolve(&map(&[("beatmapset_id", "123"), ("source", "Nope")]))
            .await
            .expect_err("unknown source");
        assert!(unknown.to_string().contains("Unknown download source"));
    }

    #[tokio::test]
    async fn passes_through_already_resolved_resource() {
        let original = ResolvedResource {
            id: 5,
            url: "https://example.invalid/5.zip".to_string(),
            headers: vec![("X-Test".to_string(), "1".to_string())],
            auth: None,
        };
        let resolved = OsuBeatmapsetResolver::new()
            .resolve(&DownloadResource::Resolved(original.clone()))
            .await
            .expect("resolved pass-through");
        assert_eq!(resolved.id, original.id);
        assert_eq!(resolved.url, original.url);
        assert_eq!(resolved.headers, original.headers);
    }

    #[tokio::test]
    async fn concurrent_resolution_is_stateless() {
        let resolver = Arc::new(OsuBeatmapsetResolver::new());
        let counter = Arc::new(AtomicU32::new(0));
        let mut handles = Vec::new();
        for _ in 0..8 {
            let resolver = Arc::clone(&resolver);
            let counter = Arc::clone(&counter);
            handles.push(tokio::spawn(async move {
                let resolved = resolver
                    .resolve(&params(&["123", "SayoApi"]))
                    .await
                    .expect("sayo");
                assert_eq!(resolved.id, 123);
                counter.fetch_add(1, Ordering::SeqCst);
            }));
        }
        for handle in handles {
            handle.await.expect("task joins");
        }
        assert_eq!(counter.load(Ordering::SeqCst), 8);
    }
}
