//! CurseForge's API (api.curseforge.com/v1). It needs a key from CurseForge's developer console,
//! so this source stays off until one is given (docs/mod-browser.md#curseforge):
//! `HORIZON_CURSEFORGE_API_KEY` in the environment, else the same variable when the launcher was
//! built (the release workflow passes the repository secret). Files carry SHA-1 and MD5; the
//! download is checked against the SHA-1.
use super::{FileRef, GAME, Kind, Project, Query, Source, SourceId, Version, modrinth::encode};
use serde_json::Value;

const API: &str = "https://api.curseforge.com/v1";
/// Minecraft's game id on CurseForge.
const MINECRAFT: u64 = 432;
/// `HashAlgo` in CurseForge's schema.
const SHA1: u64 = 1;
/// CurseForge's class id for Minecraft Worlds (maps).
const WORLDS: u64 = 17;
/// `FileRelationType::RequiredDependency`.
const REQUIRED: u64 = 3;

pub struct CurseForge {
    key: String,
}

/// CurseForge's class id for a kind.
fn class(kind: Kind) -> u64 {
    match kind {
        Kind::ResourcePack => 12,
        Kind::Modpack => 4471,
        Kind::Mod => 6,
        Kind::Shader => 6552,
        Kind::DataPack => 6945,
    }
}

/// The kind of a CurseForge class; its shader packs (the shaders/ format) are not offered.
fn kind_of(class_id: u64) -> Option<Kind> {
    Kind::ALL
        .into_iter()
        .filter(|k| *k != Kind::Shader)
        .find(|k| class(*k) == class_id)
}

/// The key: the environment's, else the one built in. Empty counts as none.
pub(super) fn key(runtime: Option<String>, built: Option<&str>) -> Option<String> {
    runtime
        .or_else(|| built.map(str::to_owned))
        .map(|k| k.trim().to_owned())
        .filter(|k| !k.is_empty())
}

/// Where a build that carries a key hands it over, at the moment CurseForge is first used
/// (the Android build registers its split key here; nothing is held as one string before).
static KEY_PROVIDER: std::sync::OnceLock<fn() -> Option<String>> = std::sync::OnceLock::new();

/// Registers the function that joins the build's key. The first registration wins.
#[allow(dead_code)]
pub fn set_key_provider(provider: fn() -> Option<String>) {
    let _ = KEY_PROVIDER.set(provider);
}

impl CurseForge {
    /// The source, when a key exists; else None and CurseForge isn't offered.
    pub fn from_env() -> Option<Self> {
        // The desktop launcher's release build embeds the key with `option_env!`; the Android
        // build never does, its key comes through `set_key_provider`.
        #[cfg(not(target_os = "android"))]
        let built = option_env!("HORIZON_CURSEFORGE_API_KEY");
        #[cfg(target_os = "android")]
        let built = None;
        key(
            std::env::var("HORIZON_CURSEFORGE_API_KEY").ok(),
            built,
        )
        .or_else(|| KEY_PROVIDER.get().and_then(|provide| provide()))
        .map(|key| Self { key })
    }

    /// The configured CurseForge client. Without any key the client is empty and every call
    /// answers that CurseForge has no key (the launcher doesn't crash).
    pub fn volt() -> Self {
        Self::from_env().unwrap_or(Self { key: String::new() })
    }

    /// Searches CurseForge shader packs (`classId = 6552`), mirroring `modrinth::search_shader_packs`.
    pub fn search_shader_packs(&self, query: &Query) -> Result<Vec<Project>, String> {
        let mut q = query.clone();
        q.kind = Kind::Shader;
        q.everything = true;
        let found = self.get(&search_url(&q))?;
        Ok(found["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| parse_mod_with_kind(m, Some(Kind::Shader)))
            .collect())
    }

    /// Searches CurseForge's Worlds (`classId = 17`): maps to play. Newest-popular first.
    pub fn search_worlds(&self, text: &str, offset: usize) -> Result<Vec<WorldHit>, String> {
        let mut url = format!(
            "{API}/mods/search?gameId={MINECRAFT}&classId={WORLDS}&sortField=2&sortOrder=desc&index={offset}&pageSize=12"
        );
        if !text.trim().is_empty() {
            url.push_str("&searchFilter=");
            url.push_str(&encode(text.trim()));
        }
        let found = self.get(&url)?;
        Ok(found["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| {
                Some(WorldHit {
                    id: m["id"].as_u64()?.to_string(),
                    title: m["name"].as_str()?.to_owned(),
                    summary: m["summary"].as_str().unwrap_or_default().to_owned(),
                    author: m["authors"][0]["name"].as_str().unwrap_or_default().to_owned(),
                    downloads: m["downloadCount"].as_f64().unwrap_or(0.) as u64,
                    icon: m["logo"]["thumbnailUrl"]
                        .as_str()
                        .filter(|u| !u.is_empty())
                        .map(str::to_owned),
                    page: m["links"]["websiteUrl"].as_str().unwrap_or_default().to_owned(),
                })
            })
            .collect())
    }

    /// The map's newest file that CurseForge lets third parties download.
    pub fn world_file(&self, id: &str) -> Result<FileRef, String> {
        let found = self.get(&format!("{API}/mods/{}/files?pageSize=50", encode(id)))?;
        let files: Vec<&Value> = found["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| f["isAvailable"].as_bool() != Some(false))
            .collect();
        pick_world_file(&files)
    }

    fn get(&self, url: &str) -> Result<Value, String> {
        if self.key.is_empty() {
            return Err("This build has no CurseForge key, so CurseForge is unavailable.".into());
        }
        let response = super::download::agent(url)
            .get(url)
            .set("x-api-key", &self.key)
            .set("Accept", "application/json")
            .call()
            .map_err(|e| match e {
                ureq::Error::Status(403, _) => "CurseForge refused the launcher's API key.".into(),
                ureq::Error::Status(code, _) => format!("CurseForge answered {code}."),
                ureq::Error::Transport(t) => format!("No connection to CurseForge: {t}"),
            })?;
        response
            .into_json()
            .map_err(|e| format!("CurseForge's answer wasn't readable: {e}"))
    }
}

pub(super) fn search_url(query: &Query) -> String {
    let mut url = format!(
        "{API}/mods/search?gameId={MINECRAFT}&classId={}&sortField={}&sortOrder=desc&index={}&pageSize={}",
        class(query.kind),
        query.filters.sort(&query.text).curseforge(),
        query.offset,
        query.limit.clamp(1, 50),
    );
    if let Some(v) = &query.filters.game_version {
        url.push_str(&format!("&gameVersion={}", encode(v)));
    } else if !query.everything && matches!(query.kind, Kind::ResourcePack | Kind::Mod) {
        url.push_str(&format!("&gameVersion={GAME}"));
    }
    if !query.text.is_empty() {
        url.push_str("&searchFilter=");
        url.push_str(&encode(&query.text));
    }
    url
}

/// CurseForge mixes Minecraft versions and loader names (`Fabric`, `NeoForge`) in one
/// list: digits first is a version, the rest are loaders, in lowercase as Modrinth names them.
fn split_versions(list: &Value) -> (Vec<String>, Vec<String>) {
    let mut versions = Vec::new();
    let mut loaders = Vec::new();
    for v in list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if v.starts_with(|c: char| c.is_ascii_digit()) {
            versions.push(v.to_owned());
        } else {
            loaders.push(v.to_ascii_lowercase());
        }
    }
    versions.sort();
    versions.dedup();
    loaders.sort();
    loaders.dedup();
    (versions, loaders)
}

pub(super) fn parse_mod(m: &Value) -> Option<Project> {
    parse_mod_with_kind(m, None)
}

fn parse_mod_with_kind(m: &Value, allow_extra: Option<Kind>) -> Option<Project> {
    let class_id = m["classId"].as_u64()?;
    let kind = kind_of(class_id).or_else(|| allow_extra.filter(|k| class(*k) == class_id))?;
    let latest = Value::Array(
        m["latestFilesIndexes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| i["gameVersion"].as_str())
            .map(|v| Value::String(v.to_owned()))
            .collect(),
    );
    let (game_versions, loaders) = split_versions(&latest);
    let icon = m["logo"]["thumbnailUrl"]
        .as_str()
        .filter(|u| !u.is_empty())
        .or_else(|| m["logo"]["url"].as_str().filter(|u| !u.is_empty()))
        .map(str::to_owned);
    Some(Project {
        source: SourceId::CurseForge,
        id: m["id"].as_u64()?.to_string(),
        slug: m["slug"].as_str().unwrap_or_default().to_owned(),
        title: m["name"].as_str().unwrap_or_default().to_owned(),
        summary: m["summary"].as_str().unwrap_or_default().to_owned(),
        author: m["authors"][0]["name"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        downloads: m["downloadCount"].as_f64().unwrap_or(0.) as u64,
        page: m["links"]["websiteUrl"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        icon,
        // CurseForge's API doesn't say; the project page does.
        license: String::new(),
        kind,
        game_versions,
        loaders,
    })
}

pub(super) fn parse_file(f: &Value) -> Option<Version> {
    let (game_versions, loaders) = split_versions(&f["gameVersions"]);
    let name = f["fileName"].as_str()?.to_owned();
    let sha1 = f["hashes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|h| h["algo"].as_u64() == Some(SHA1))
        .and_then(|h| h["value"].as_str())
        .map(str::to_ascii_lowercase);
    let url = f["downloadUrl"].as_str().filter(|u| !u.is_empty());
    let files = url
        .map(|url| {
            vec![FileRef {
                url: url.to_owned(),
                name: name.clone(),
                size: f["fileLength"].as_u64().unwrap_or(0),
                sha512: None,
                sha256: None,
                sha1,
                primary: true,
            }]
        })
        .unwrap_or_default();
    Some(Version {
        id: f["id"].as_u64()?.to_string(),
        number: f["displayName"].as_str().unwrap_or(&name).to_owned(),
        published: f["fileDate"].as_str().unwrap_or_default().to_owned(),
        game_versions,
        loaders,
        files,
        required: f["dependencies"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| d["relationType"].as_u64() == Some(REQUIRED))
            .filter_map(|d| d["modId"].as_u64().map(|id| id.to_string()))
            .collect(),
        blocked: url
            .is_none()
            .then(|| "Its author allows downloads from CurseForge's own site only.".to_owned()),
    })
}

impl Source for CurseForge {
    fn id(&self) -> SourceId {
        SourceId::CurseForge
    }

    fn search(&self, query: &Query) -> Result<Vec<Project>, String> {
        if query.kind == Kind::Shader {
            return Err(super::SHADERS_ON_HORIZON.into());
        }
        let found = self.get(&search_url(query))?;
        Ok(found["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(parse_mod)
            .collect())
    }

    fn project(&self, id: &str) -> Result<Project, String> {
        let m = self.get(&format!("{API}/mods/{}", encode(id)))?;
        parse_mod(&m["data"])
            .ok_or_else(|| format!("CurseForge: {id} is not a pack Horizon loads."))
    }

    fn versions(&self, project: &Project) -> Result<Vec<Version>, String> {
        let found = self.get(&format!(
            "{API}/mods/{}/files?pageSize=50",
            encode(&project.id)
        ))?;
        let mut all: Vec<Version> = found["data"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|f| f["isAvailable"].as_bool() != Some(false))
            .filter_map(parse_file)
            .collect();
        all.sort_by(|a, b| b.published.cmp(&a.published));
        Ok(all)
    }
}

/// A map in a CurseForge search.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldHit {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub author: String,
    pub downloads: u64,
    pub icon: Option<String>,
    pub page: String,
}

/// The newest `.zip` among a map's files with a download link. A map whose author keeps
/// downloads to CurseForge's own site has none: say so instead of failing quietly.
pub(super) fn pick_world_file(files: &[&Value]) -> Result<FileRef, String> {
    let mut parsed: Vec<(String, FileRef)> = files
        .iter()
        .filter_map(|f| {
            let v = parse_file(f)?;
            let file = v.files.into_iter().next()?;
            file.name
                .to_ascii_lowercase()
                .ends_with(".zip")
                .then_some((v.published, file))
        })
        .collect();
    parsed.sort_by(|a, b| b.0.cmp(&a.0));
    parsed.into_iter().next().map(|(_, f)| f).ok_or_else(|| {
        "This map's author only allows downloads from CurseForge's own website, so it can't be \
         installed from here. Download the ZIP there and use Import Map."
            .to_string()
    })
}
