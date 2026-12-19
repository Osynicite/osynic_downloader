use crate::error::Result;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

/// osu! direct 下载地址模板。
///
/// `username` 会被百分号编码后填入，`hashed_password` 是密码的小写十六进制 MD5。
pub const OSU_DIRECT_URL_TEMPLATE: &str =
    "https://osu.ppy.sh/d/{beatmapset_id}?u={username}&h={hashed_password}&vv=2";

const NAMED_PLACEHOLDERS: [&str; 3] = ["{beatmapset_id}", "{username}", "{hashed_password}"];

fn encode_query_value(value: &str) -> String {
    utf8_percent_encode(value, NON_ALPHANUMERIC).to_string()
}

/// 校验 `base_url` 模板是否符合约定。
///
/// 合法模板只有两种：
///
/// 1. 恰好一个 `{}`，且不包含任何命名占位符，此时 `requires_osu_login` 必须为 `false`；
/// 2. 恰好包含 `{beatmapset_id}`、`{username}`、`{hashed_password}` 各一次且没有 `{}`，
///    此时 `requires_osu_login` 必须为 `true`。
///
/// 其他情况（缺少、重复或混合占位符）都返回错误，避免生成残留占位符的 URL。
pub fn validate_dapi_base_url(base_url: &str, requires_osu_login: bool) -> Result<()> {
    let url_rule = "If base_url contains only one '{}' then requires_osu_login must be false. If base_url contains '{beatmapset_id}', '{username}' and '{hashed_password}' then requires_osu_login must be true. Other cases are invalid";
    let anonymous = base_url.matches("{}").count();
    let named_counts: Vec<usize> = NAMED_PLACEHOLDERS
        .iter()
        .map(|placeholder| base_url.matches(placeholder).count())
        .collect();
    let has_named = named_counts.iter().any(|count| *count > 0);

    let valid = if anonymous == 1 && !has_named {
        !requires_osu_login
    } else if anonymous == 0 && named_counts == [1, 1, 1] {
        requires_osu_login
    } else {
        false
    };

    if valid {
        Ok(())
    } else {
        Err(format!("Invalid base_url: {}. {}", base_url, url_rule).into())
    }
}

pub fn form_url_no_osu_login(base_url: &str, beatmapset_id: &u32) -> Result<String> {
    validate_dapi_base_url(base_url, false)?;
    Ok(base_url.replace("{}", &beatmapset_id.to_string()))
}

/// 填充登录模板。调用方必须先用 [`validate_dapi_base_url`] 校验模板。
fn render_login_url(
    base_url: &str,
    beatmapset_id: &u32,
    username: &str,
    hashed_password: &str,
) -> String {
    // 用户名与哈希都先做百分号编码，不会向模板引入新的占位符或查询参数。
    base_url
        .replace("{beatmapset_id}", &beatmapset_id.to_string())
        .replace("{username}", &encode_query_value(username))
        .replace("{hashed_password}", &encode_query_value(hashed_password))
}

pub fn form_url_requires_osu_login(
    base_url: &str,
    beatmapset_id: &u32,
    username: &str,
    hashed_password: &str,
) -> Result<String> {
    validate_dapi_base_url(base_url, true)?;
    Ok(render_login_url(
        base_url,
        beatmapset_id,
        username,
        hashed_password,
    ))
}

/// 按凭据是否齐全选择模板并构造 URL。
///
/// 两个凭据参数都非空时使用登录模板，否则使用匿名模板并执行对应校验。
pub fn form_url(
    base_url: &str,
    beatmapset_id: &u32,
    username: &str,
    hashed_password: &str,
) -> Result<String> {
    if username.is_empty() || hashed_password.is_empty() {
        form_url_no_osu_login(base_url, beatmapset_id)
    } else {
        form_url_requires_osu_login(base_url, beatmapset_id, username, hashed_password)
    }
}

/// 构造 osu! direct 下载 URL，用户名会做百分号编码。
pub fn form_osu_direct_url(beatmapset_id: &u32, username: &str, hashed_password: &str) -> String {
    render_login_url(
        OSU_DIRECT_URL_TEMPLATE,
        beatmapset_id,
        username,
        hashed_password,
    )
}

pub fn form_osu_apiv2_url(beatmapset_id: &u32) -> String {
    format!("https://osu.ppy.sh/beatmapsets/{}/download", beatmapset_id)
}

pub fn form_sayo_api_url(beatmapset_id: &u32) -> String {
    format!(
        "https://txy1.sayobot.cn/beatmaps/download/full/{}?server=auto",
        beatmapset_id
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAYO_TEMPLATE: &str = "https://txy1.sayobot.cn/beatmaps/download/full/{}?server=auto";

    #[test]
    fn accepts_matching_templates() {
        assert!(validate_dapi_base_url(SAYO_TEMPLATE, false).is_ok());
        assert!(validate_dapi_base_url(OSU_DIRECT_URL_TEMPLATE, true).is_ok());
    }

    #[test]
    fn rejects_mismatched_login_flag() {
        assert!(validate_dapi_base_url(SAYO_TEMPLATE, true).is_err());
        assert!(validate_dapi_base_url(OSU_DIRECT_URL_TEMPLATE, false).is_err());
    }

    #[test]
    fn rejects_mixed_or_incomplete_templates() {
        let mixed = "https://osu.ppy.sh/d/{}?u={username}&h={hashed_password}";
        let duplicate =
            "https://osu.ppy.sh/d/{beatmapset_id}/{beatmapset_id}?u={username}&h={hashed_password}";
        let missing = "https://osu.ppy.sh/d/{beatmapset_id}?u={username}";
        let anonymous_twice = "https://example.invalid/{}/{}";
        for template in [mixed, duplicate, missing, anonymous_twice] {
            assert!(
                validate_dapi_base_url(template, false).is_err(),
                "template should be rejected: {template}"
            );
            assert!(
                validate_dapi_base_url(template, true).is_err(),
                "template should be rejected: {template}"
            );
        }
    }

    #[test]
    fn fills_anonymous_template() {
        let url = form_url_no_osu_login(SAYO_TEMPLATE, &1538879).expect("valid template");
        assert_eq!(
            url,
            "https://txy1.sayobot.cn/beatmaps/download/full/1538879?server=auto"
        );
    }

    #[test]
    fn encodes_username_as_single_query_value() {
        let url = form_url_requires_osu_login(
            OSU_DIRECT_URL_TEMPLATE,
            &42,
            "a&vv=1 b#c+d/e%f",
            "0123456789abcdef0123456789abcdef",
        )
        .expect("valid template");
        assert_eq!(
            url,
            "https://osu.ppy.sh/d/42?u=a%26vv%3D1%20b%23c%2Bd%2Fe%25f&h=0123456789abcdef0123456789abcdef&vv=2"
        );
    }

    #[test]
    fn encodes_non_ascii_username() {
        let url = form_osu_direct_url(&7, "ハコ", "hash");
        assert_eq!(
            url,
            "https://osu.ppy.sh/d/7?u=%E3%83%8F%E3%82%B3&h=hash&vv=2"
        );
    }

    #[test]
    fn chooses_template_by_credentials() {
        assert!(
            form_url(OSU_DIRECT_URL_TEMPLATE, &42, "", "").is_err(),
            "login template must not be filled anonymously"
        );
        assert!(
            form_url(SAYO_TEMPLATE, &42, "user", "hash").is_err(),
            "anonymous template must not be filled with credentials"
        );
        let url = form_url(OSU_DIRECT_URL_TEMPLATE, &42, "user", "hash").expect("valid template");
        assert!(url.starts_with("https://osu.ppy.sh/d/42?u=user&h=hash"));
    }

    #[test]
    fn convenience_urls_are_stable() {
        assert_eq!(
            form_osu_apiv2_url(&9),
            "https://osu.ppy.sh/beatmapsets/9/download"
        );
        assert_eq!(
            form_sayo_api_url(&9),
            "https://txy1.sayobot.cn/beatmaps/download/full/9?server=auto"
        );
        assert_eq!(
            form_osu_direct_url(&9, "user", "hash"),
            "https://osu.ppy.sh/d/9?u=user&h=hash&vv=2"
        );
    }
}
