//! The index and its files share a single, configured directory. No URL from
//! downloaded metadata may choose a host or escape that directory.
use crate::pack::{self, Identity};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::HashSet, sync::OnceLock, time::Duration};
use ureq::{http::Uri, Agent};

const INDEX_LIMIT: usize = 512 * 1024;
const PREVIEW_LIMIT: usize = 256 * 1024;
const SAMPLE: &[u8] = include_bytes!("../examples/rabbit-v1.zip");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Index {
    schema_version: u32,
    packs: Vec<Entry>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Entry {
    pub theme: Identity,
    pub role: Identity,
    pub author: String,
    pub version: u32,
    pub schema_version: u32,
    pub bytes: usize,
    pub min_app_version: String,
    pub preview: String,
    pub url: String,
    pub sha256: String,
    pub preview_sha256: String,
}

fn version(s: &str) -> Option<[u32; 3]> {
    let mut parts = s.split('.');
    let mut out = [0; 3];
    for n in &mut out {
        let part = parts.next()?;
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *n = part.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

fn filename(name: &str, suffix: &str) -> bool {
    name.len() <= 180
        && name.ends_with(suffix)
        && !name.starts_with('.')
        && !name.contains("..")
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-'))
}

impl Entry {
    pub fn key(&self) -> String {
        format!("github:{}:{}", self.theme.id, self.role.id)
    }

    pub fn compatible(&self) -> bool {
        self.schema_version == 1
            && version(&self.min_app_version).is_some_and(|min| {
                version(concat!(
                    env!("CARGO_PKG_VERSION_MAJOR"),
                    ".",
                    env!("CARGO_PKG_VERSION_MINOR"),
                    ".",
                    env!("CARGO_PKG_VERSION_PATCH")
                ))
                .is_some_and(|cur| min <= cur)
            })
    }

    fn valid(&self) -> bool {
        self.version > 0
            && self.schema_version > 0
            && version(&self.min_app_version).is_some()
            && pack::label(&self.author, 64)
            && [&self.theme, &self.role]
                .iter()
                .all(|v| pack::valid_id(&v.id) && pack::label(&v.name, 12))
            && (1..=pack::MAX_ZIP).contains(&self.bytes)
            && filename(&self.url, ".zip")
            && filename(&self.preview, ".png")
            && [&self.sha256, &self.preview_sha256].iter().all(|s| {
                s.len() == 64
                    && s.bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            })
    }
}

fn directory(index: &str) -> Result<&str, String> {
    let err = "外观目录地址无效";
    let uri: Uri = index.parse().map_err(|_| err)?;
    let local = uri.scheme_str() == Some("http")
        && uri.host() == Some("127.0.0.1")
        && matches!(uri.port_u16(), Some(1..));
    if (!local && uri.scheme_str() != Some("https"))
        || uri.host().is_none_or(str::is_empty)
        || index.contains(['@', '?', '#', '\\'])
        || !uri.path().ends_with("/index.json")
    {
        return Err(err.into());
    }
    index.strip_suffix("index.json").ok_or_else(|| err.into())
}

#[cfg(test)]
fn index_url() -> Option<String> {
    // Tests must never consult a developer's or a release builder's real catalog.
    None
}

#[cfg(not(test))]
fn index_url() -> Option<String> {
    let default = option_env!("EARNED_CATALOG_URL").unwrap_or(
        "https://raw.githubusercontent.com/huang-qi/earned-today/main/catalog/v1/index.json",
    );
    let url = std::env::var("EARNED_CATALOG_URL").unwrap_or_else(|_| default.to_owned());
    (!url.is_empty()).then_some(url)
}

pub fn demo() -> bool {
    index_url().is_none()
}

pub fn submission_url() -> Option<String> {
    submission_for(&index_url()?)
}

// Derive the form from the configured repository, never from downloaded data.
fn submission_for(index: &str) -> Option<String> {
    let path = directory(index)
        .ok()?
        .strip_prefix("https://raw.githubusercontent.com/")?
        .strip_suffix('/')?;
    let (owner, rest) = path.split_once('/')?;
    let (repo, reference) = rest.split_once('/')?;
    if !(1..=39).contains(&owner.len())
        || owner.starts_with('-')
        || owner.ends_with('-')
        || owner.contains("--")
        || !owner
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        || !(1..=100).contains(&repo.len())
        || matches!(repo, "." | "..")
        || !repo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        || reference
            .split('/')
            .any(|s| matches!(s, "" | "." | "..") || s.contains('%'))
    {
        return None;
    }
    Some(format!(
        "https://github.com/{owner}/{repo}/issues/new?template=appearance.yml"
    ))
}

fn get(index: &str, file: &str, limit: usize) -> Result<Vec<u8>, String> {
    let base = directory(index)?;
    static AGENT: OnceLock<Agent> = OnceLock::new();
    let agent = AGENT.get_or_init(|| {
        let config = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .timeout_connect(Some(Duration::from_secs(6)))
            .max_redirects(0);
        // A loopback test server must not go through a system proxy.
        let config = if base.starts_with("http://") {
            config.proxy(None)
        } else {
            config
        };
        config.build().into()
    });
    let mut response = agent
        .get(format!("{base}{file}"))
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401 | 403 | 404) => "外观目录或文件尚未公开",
            ureq::Error::Timeout(_) => "下载超时，请重试",
            _ => "下载失败，请检查网络",
        })?;
    if response.status() != 200 {
        return Err("外观服务器响应异常".into());
    }
    response
        .body_mut()
        .with_config()
        .limit(limit as u64)
        .read_to_vec()
        .map_err(|e| match e {
            ureq::Error::BodyExceedsLimit(_) => "下载文件超过大小限制".into(),
            _ => "下载中断，请重试".into(),
        })
}

fn parse_index(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    if bytes.len() > INDEX_LIMIT {
        return Err("外观目录过大".into());
    }
    let index: Index = serde_json::from_slice(bytes).map_err(|_| "外观目录格式错误")?;
    if index.schema_version != 1 || index.packs.len() > 500 {
        return Err("不支持该外观目录".into());
    }
    let mut keys = HashSet::new();
    for entry in &index.packs {
        if !entry.valid() || !keys.insert(entry.key()) {
            return Err("外观目录含无效或重复条目".into());
        }
    }
    Ok(index.packs)
}

pub fn fetch() -> Result<Vec<Entry>, String> {
    if let Some(index) = index_url() {
        return parse_index(&get(&index, "index.json", INDEX_LIMIT)?);
    }
    Ok(vec![sample_entry()?])
}

fn sample_entry() -> Result<Entry, String> {
    let sample = pack::parse(SAMPLE)?;
    let m = sample.manifest;
    Ok(Entry {
        theme: m.theme,
        role: m.role,
        author: m.author,
        version: m.version,
        schema_version: m.schema_version,
        bytes: SAMPLE.len(),
        min_app_version: "0.5.0".into(),
        preview: "rabbit-v1.png".into(),
        url: "rabbit-v1.zip".into(),
        sha256: format!("{:x}", Sha256::digest(SAMPLE)),
        preview_sha256: format!("{:x}", Sha256::digest(&sample.preview)),
    })
}

fn verify_preview(entry: &Entry, data: &[u8]) -> Result<(), String> {
    if data.len() > PREVIEW_LIMIT || format!("{:x}", Sha256::digest(data)) != entry.preview_sha256 {
        return Err("预览图校验失败".into());
    }
    pack::rgba(data, 296, 152).map_err(|_| "预览图格式错误")?;
    Ok(())
}

pub fn preview(entry: &Entry) -> Result<Vec<u8>, String> {
    if !entry.valid() {
        return Err("预览图信息无效".into());
    }
    let data = match index_url() {
        Some(index) => get(&index, &entry.preview, PREVIEW_LIMIT)?,
        None => pack::parse(SAMPLE)?.preview,
    };
    verify_preview(entry, &data)?;
    Ok(data)
}

fn verify_pack(entry: &Entry, data: &[u8]) -> Result<(), String> {
    if data.len() != entry.bytes || format!("{:x}", Sha256::digest(data)) != entry.sha256 {
        return Err("外观包长度或摘要不符".into());
    }
    let manifest = pack::parse(data).map_err(|_| "外观包内容无效")?.manifest;
    if manifest.schema_version != entry.schema_version
        || manifest.version != entry.version
        || manifest.theme.id != entry.theme.id
        || manifest.theme.name != entry.theme.name
        || manifest.role.id != entry.role.id
        || manifest.role.name != entry.role.name
        || manifest.author != entry.author
    {
        return Err("外观包与目录不符".into());
    }
    Ok(())
}

pub fn download(entry: &Entry) -> Result<Vec<u8>, String> {
    if !entry.valid() || !entry.compatible() {
        return Err("当前版本不支持此外观".into());
    }
    let data = match index_url() {
        Some(index) => get(&index, &entry.url, entry.bytes)?,
        None => SAMPLE.to_vec(),
    };
    verify_pack(entry, &data)?;
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    // Opt-in check of a staged catalog. Use only a loopback server and a temporary profile.
    #[test]
    #[ignore = "start the local catalog and set EARNED_TEST_CATALOG_URL"]
    fn staged_catalog_round_trip() {
        let url = std::env::var("EARNED_TEST_CATALOG_URL").unwrap();
        assert!(directory(&url).unwrap().starts_with("http://127.0.0.1:"));
        let entries = parse_index(&get(&url, "index.json", INDEX_LIMIT).unwrap()).unwrap();
        assert!(!entries.is_empty());
        let root = crate::model::appearances();
        for entry in &entries {
            assert!(entry.compatible(), "{}", entry.key());
            verify_preview(entry, &get(&url, &entry.preview, PREVIEW_LIMIT).unwrap()).unwrap();
            let zip = get(&url, &entry.url, entry.bytes).unwrap();
            verify_pack(entry, &zip).unwrap();
            let (key, _) = pack::install(&root, "github", &zip).unwrap();
            assert_eq!(key, entry.key());
            assert_eq!(
                pack::load(&root, &key).unwrap().manifest.version,
                entry.version
            );
            println!("{} v{} OK", key, entry.version);
        }
        assert_eq!(pack::list(&root).len(), entries.len());
    }

    #[test]
    fn offline_sample_preserves_the_catalog_identity_and_checks() {
        let entry = sample_entry().unwrap();
        assert_eq!(entry.key(), "github:demo.forest:rabbit");
        assert_eq!(entry.version, 1);
        assert!(entry.valid() && entry.compatible());
        verify_pack(&entry, SAMPLE).unwrap();
        if demo() {
            assert!(submission_url().is_none());
            let mut entries = fetch().unwrap();
            assert_eq!(entries.len(), 1);
            let mut item = entries.pop().unwrap();
            assert_eq!(
                preview(&item).unwrap(),
                pack::parse(SAMPLE).unwrap().preview
            );
            assert_eq!(download(&item).unwrap(), SAMPLE);
            item.preview_sha256 = "0".repeat(64);
            item.sha256 = "0".repeat(64);
            assert!(preview(&item).is_err());
            assert!(download(&item).is_err());
        }
        assert!(get("", "index.json", INDEX_LIMIT).is_err());
    }

    #[test]
    fn submission_form_only_uses_a_configured_raw_github_repository() {
        assert_eq!(
            submission_for(
                "https://raw.githubusercontent.com/artist-1/skins_v1.0/main/catalog/v1/index.json"
            )
            .as_deref(),
            Some("https://github.com/artist-1/skins_v1.0/issues/new?template=appearance.yml")
        );
        for url in [
            "http://127.0.0.1:8080/index.json",
            "https://raw.githubusercontent.com.example.org/org/repo/main/index.json",
            "https://raw.githubusercontent.com/org/repo/index.json",
            "https://raw.githubusercontent.com/-org/repo/main/index.json",
            "https://raw.githubusercontent.com/a--b/repo/main/index.json",
            "https://raw.githubusercontent.com/org/../main/index.json",
            "https://raw.githubusercontent.com/org/re%2Fpo/main/index.json",
            "https://raw.githubusercontent.com/org/repo/main/../../index.json",
            "https://raw.githubusercontent.com/org/repo/main/index.json?token=secret",
        ] {
            assert_eq!(submission_for(url), None, "{url}");
        }
    }

    #[test]
    fn index_and_files_stay_on_the_configured_origin() {
        for root in [
            "https://example.org/main/",
            "http://127.0.0.1:8080/",
            "http://127.0.0.1:8080/catalog/v1/",
        ] {
            assert_eq!(directory(&format!("{root}index.json")).unwrap(), root);
        }
        for url in [
            "http://example.org/index.json",
            "http://127.0.0.1:8080@other/index.json",
            "https://example.org/index.json?key=secret",
            "file:///tmp/index.json",
        ] {
            assert!(directory(url).is_err());
        }
        for name in [
            "../abc.zip",
            "https://host/abc.zip",
            "a%2fb.zip",
            "a.zip#b.zip",
            ".zip",
        ] {
            assert!(!filename(name, ".zip"));
        }
    }

    #[test]
    fn every_listed_package_loads_in_the_client() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalog/v1");
        let entries = parse_index(&fs::read(root.join("index.json")).unwrap()).unwrap();
        for entry in entries {
            verify_preview(&entry, &fs::read(root.join(&entry.preview)).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", entry.key()));
            verify_pack(&entry, &fs::read(root.join(&entry.url)).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", entry.key()));
        }
    }

    #[test]
    fn generated_catalog_matches_files_and_detects_tampering() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalog/v1");
        let index = fs::read(root.join("index.json")).unwrap();
        let mut entry = parse_index(&index)
            .unwrap()
            .into_iter()
            .find(|e| e.key() == "github:demo.forest:rabbit")
            .unwrap();
        assert!(entry.compatible());
        let image = fs::read(root.join(&entry.preview)).unwrap();
        verify_preview(&entry, &image).unwrap();
        assert!(verify_preview(&entry, &image[1..]).is_err());
        let mut archive = fs::read(root.join(&entry.url)).unwrap();
        verify_pack(&entry, &archive).unwrap();
        entry.role.name.push('A');
        assert!(verify_pack(&entry, &archive).is_err());
        entry.role.name.pop();
        archive[0] ^= 1;
        assert!(verify_pack(&entry, &archive).is_err());
        entry.min_app_version = "99.0.0".into();
        assert!(!entry.compatible());
        let mut bad: serde_json::Value = serde_json::from_slice(&index).unwrap();
        let duplicate = bad["packs"][0].clone();
        bad["packs"].as_array_mut().unwrap().push(duplicate);
        assert!(parse_index(&serde_json::to_vec(&bad).unwrap()).is_err());
    }

    #[test]
    fn oversized_or_untrusted_metadata_is_rejected_before_get() {
        let index = include_bytes!("../catalog/v1/index.json");
        let mut item = parse_index(index).unwrap().remove(0);
        item.url = "../other.zip".into();
        assert!(!item.valid());
        item.url = "safe.zip".into();
        item.bytes = pack::MAX_ZIP + 1;
        assert!(!item.valid());
        item.bytes = 1;
        item.preview = "other/preview.png".into();
        assert!(!item.valid());
        let bad_png = include_bytes!("../examples/rabbit/avatar.png");
        item.preview_sha256 = format!("{:x}", Sha256::digest(bad_png));
        assert!(verify_preview(&item, bad_png).is_err());
        let mut oversized = index.to_vec();
        oversized.resize(INDEX_LIMIT + 1, b' ');
        assert!(parse_index(&oversized).is_err());
    }
}
