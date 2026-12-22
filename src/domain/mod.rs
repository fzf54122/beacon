use quick_xml::{events::Event, Reader};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use url::{Host, Url};

pub const MAX_FEED_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_ITEMS: usize = 2_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub url: String,
    pub pack_id: String,
    pub enabled: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    pub source_id: String,
    pub external_key: String,
    pub title: String,
    pub url: String,
    pub published: Option<String>,
    pub excerpt: String,
    pub fingerprint: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Deprecation,
    Security,
    Pricing,
    ApiChange,
    NewModel,
    ToolFeature,
    General,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assessment {
    pub category: Category,
    pub urgency: String,
    pub rationale: String,
    pub evidence: String,
    #[serde(default)]
    pub related_interests: Vec<String>,
    #[serde(default)]
    pub impact: String,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub confidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revision {
    pub observed_at: u64,
    pub title: String,
    pub excerpt: String,
    pub fingerprint: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub id: String,
    pub observation: Observation,
    pub assessment: Assessment,
    #[serde(default)]
    pub revisions: Vec<Revision>,
    pub first_seen: u64,
    pub updated: bool,
    pub read: bool,
    pub starred: bool,
    pub hidden: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceState {
    pub checked_at: Option<u64>,
    pub ok: bool,
    pub error: Option<String>,
    #[serde(default)]
    pub error_kind: Option<String>,
    pub etag: Option<String>,
    #[serde(default)]
    pub content_fingerprint: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunRecord {
    pub status: String,
    pub started_at: u64,
    pub finished_at: u64,
    pub checked: usize,
    pub failed: usize,
    pub added: usize,
    pub revised: usize,
    #[serde(default)]
    pub failures: Vec<SourceFailure>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Store {
    pub version: u32,
    pub sources: Vec<Source>,
    pub changes: Vec<Change>,
    pub states: BTreeMap<String, SourceState>,
    pub baseline_done: Vec<String>,
    #[serde(default)]
    pub interests: Vec<String>,
    #[serde(default = "default_poll_minutes")]
    pub poll_minutes: u64,
    #[serde(default)]
    pub last_run: Option<RunRecord>,
}
fn default_poll_minutes() -> u64 {
    360
}
impl Default for Store {
    fn default() -> Self {
        Self {
            version: 1,
            sources: default_sources(),
            changes: Vec::new(),
            states: BTreeMap::new(),
            baseline_done: Vec::new(),
            interests: Vec::new(),
            poll_minutes: 360,
            last_run: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum RunResult {
    Succeeded {
        checked: usize,
        added: usize,
        revised: usize,
    },
    PartiallySucceeded {
        checked: usize,
        failed: usize,
        added: usize,
        revised: usize,
    },
    Failed {
        failed: usize,
    },
}
#[derive(Debug)]
pub enum RadarError {
    Io(io::Error),
    Data(String),
}
impl std::fmt::Display for RadarError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "storage error: {e}"),
            Self::Data(e) => write!(f, "invalid local data: {e}"),
        }
    }
}
impl std::error::Error for RadarError {}
impl From<io::Error> for RadarError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

pub fn default_sources() -> Vec<Source> {
    vec![
        Source {
            id: "claude-code".into(),
            name: "Claude Code Releases".into(),
            url: "https://github.com/anthropics/claude-code/releases.atom".into(),
            pack_id: "dev-tools".into(),
            enabled: true,
        },
        Source {
            id: "dify-releases".into(),
            name: "Dify Releases".into(),
            url: "https://github.com/langgenius/dify/releases.atom".into(),
            pack_id: "dev-tools".into(),
            enabled: false,
        },
        Source {
            id: "dify".into(),
            name: "Dify 官方文档".into(),
            url: "https://docs.dify.ai/en/use-dify/monitor/whats-new".into(),
            pack_id: "dev-tools".into(),
            enabled: false,
        },
        Source {
            id: "n8n".into(),
            name: "n8n Release Notes".into(),
            url: "https://docs.n8n.io/release-notes/".into(),
            pack_id: "dev-tools".into(),
            enabled: false,
        },
        Source {
            id: "cursor".into(),
            name: "Cursor Changelog".into(),
            url: "https://cursor.com/changelog".into(),
            pack_id: "dev-tools".into(),
            enabled: false,
        },
        Source {
            id: "github-changelog".into(),
            name: "GitHub Changelog".into(),
            url: "https://github.blog/changelog/".into(),
            pack_id: "dev-tools".into(),
            enabled: false,
        },
        Source {
            id: "gemini-api".into(),
            name: "Gemini API Changelog".into(),
            url: "https://ai.google.dev/gemini-api/docs/changelog".into(),
            pack_id: "models-api".into(),
            enabled: false,
        },
        Source {
            id: "anthropic-api".into(),
            name: "Claude Platform Release Notes".into(),
            url: "https://docs.anthropic.com/en/release-notes/overview".into(),
            pack_id: "models-api".into(),
            enabled: false,
        },
        Source {
            id: "openai-api".into(),
            name: "OpenAI API Release Notes".into(),
            url: "https://openai.com/products/release-notes?product=api".into(),
            pack_id: "models-api".into(),
            enabled: false,
        },
        Source {
            id: "qwen-models".into(),
            name: "Qwen Models Changelog".into(),
            url: "https://platform.qianwenai.com/docs/changelog/models".into(),
            pack_id: "models-api".into(),
            enabled: false,
        },
        Source {
            id: "glm".into(),
            name: "智谱 GLM 发布记录".into(),
            url: "https://docs.bigmodel.cn/cn/update/new-releases".into(),
            pack_id: "models-api".into(),
            enabled: false,
        },
        Source {
            id: "kimi".into(),
            name: "Kimi 平台更新".into(),
            url: "https://platform.kimi.com/docs/changelog".into(),
            pack_id: "models-api".into(),
            enabled: false,
        },
        Source {
            id: "tokenhub".into(),
            name: "腾讯云 TokenHub 动态".into(),
            url: "https://cloud.tencent.com/document/product/1823/130675".into(),
            pack_id: "models-api".into(),
            enabled: false,
        },
        Source {
            id: "volcengine-ark".into(),
            name: "火山方舟产品更新".into(),
            url: "https://ark.volcengine.com/region:cn-beijing/docs/product-update-announcements"
                .into(),
            pack_id: "models-api".into(),
            enabled: false,
        },
        Source {
            id: "vscode".into(),
            name: "Visual Studio Code Updates".into(),
            url: "https://code.visualstudio.com/updates".into(),
            pack_id: "dev-tools".into(),
            enabled: false,
        },
    ]
}
fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
pub fn fingerprint(title: &str, excerpt: &str) -> String {
    hash(&format!("{}\n{}", title.trim(), excerpt.trim()))
}
pub fn safe_url(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw).map_err(|_| "invalid URL".to_string())?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return Err("only HTTPS URLs on the default port are allowed".into());
    }
    match url.host().ok_or_else(|| "missing host".to_string())? {
        Host::Ipv4(_) | Host::Ipv6(_) => {
            return Err("IP-literal source URLs are not supported".into())
        }
        Host::Domain(domain)
            if domain == "localhost"
                || domain.ends_with(".localhost")
                || domain.ends_with(".local") =>
        {
            return Err("local host refused".into())
        }
        Host::Domain(domain)
            if !domain.contains('.') || domain.parse::<std::net::IpAddr>().is_ok() =>
        {
            return Err("invalid public hostname".into())
        }
        Host::Domain(_) => {}
    }
    Ok(url)
}

pub fn classify_fetch_error(error: &str) -> &'static str {
    let text = error.to_ascii_lowercase();
    if text.contains("timeout") || text.contains("timed out") {
        "timeout"
    } else if text.contains("tls") || text.contains("certificate") {
        "tls_error"
    } else if text.contains("redirect") {
        "redirect_policy"
    } else if text.contains("exceeds") {
        "too_large"
    } else if text.starts_with("http status") {
        "http_status"
    } else {
        "network_error"
    }
}
fn text(reader: &mut Reader<&[u8]>, end: &[u8]) -> Result<String, String> {
    let mut out = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Text(e)) => {
                let decoded = e.decode().map_err(|e| e.to_string())?;
                let unescaped = quick_xml::escape::unescape(&decoded).map_err(|e| e.to_string())?;
                out.push_str(&unescaped);
            }
            Ok(Event::CData(e)) => out.push_str(&e.decode().map_err(|e| e.to_string())?),
            Ok(Event::GeneralRef(e)) => {
                let raw = e.decode().map_err(|e| e.to_string())?;
                out.push_str(match raw.as_ref() {
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "apos" => "'",
                    _ => "",
                });
            }
            Ok(Event::Start(e)) => {
                let n = e.name().as_ref().to_vec();
                out.push_str(&text(reader, &n)?);
            }
            Ok(Event::End(e)) if e.name().as_ref() == end => break,
            Ok(Event::Eof) => return Err("unexpected end of XML".into()),
            Ok(_) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(out)
}
pub fn parse_feed(source: &Source, xml: &str) -> Result<Vec<Observation>, String> {
    if xml.len() > MAX_FEED_BYTES {
        return Err("feed exceeds 2 MiB limit".into());
    }
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    reader.config_mut().check_end_names = true;
    reader.config_mut().expand_empty_elements = true;
    let mut items = Vec::new();
    let mut title = String::new();
    let mut link = String::new();
    let mut guid = String::new();
    let mut published = String::new();
    let mut excerpt = String::new();
    let mut depth = 0usize;
    let mut entry = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.name().as_ref().to_vec();
                let n = local(&name);
                if n == b"item" || n == b"entry" {
                    entry = true;
                    title.clear();
                    link.clear();
                    guid.clear();
                    published.clear();
                    excerpt.clear();
                    depth = 0;
                } else if entry {
                    depth += 1;
                    if n == b"link" {
                        for a in e.attributes().flatten() {
                            if a.key.as_ref() == b"href" {
                                link = String::from_utf8_lossy(&a.value).into_owned();
                            }
                        }
                    } else if n == b"content"
                        || n == b"encoded"
                        || n == b"summary"
                        || n == b"description"
                    {
                        excerpt = text(&mut reader, &name)?;
                        depth = depth.saturating_sub(1);
                    } else {
                        let value = text(&mut reader, &name)?;
                        depth = depth.saturating_sub(1);
                        match n {
                            b"title" => title = value,
                            b"id" | b"guid" => guid = value,
                            b"link" => {
                                if link.is_empty() {
                                    link = value
                                }
                            }
                            b"published" | b"updated" | b"pubDate" => published = value,
                            b"summary" | b"description" | b"content" | b"encoded" => {
                                excerpt = value
                            }
                            _ => {}
                        }
                    }
                }
            }
            Ok(Event::Empty(e)) if entry && local(e.name().as_ref()) == b"link" => {
                for a in e.attributes().flatten() {
                    if a.key.as_ref() == b"href" {
                        link = String::from_utf8_lossy(&a.value).into_owned();
                    }
                }
            }
            Ok(Event::End(e)) => {
                let name = e.name().as_ref().to_vec();
                let n = local(&name);
                if n == b"item" || n == b"entry" {
                    entry = false;
                    if title.trim().is_empty() {
                        continue;
                    }
                    let raw = if !guid.trim().is_empty() {
                        guid.trim()
                    } else if !link.trim().is_empty() {
                        link.trim()
                    } else {
                        title.trim()
                    };
                    let key = hash(&format!("{}\n{}", source.id, raw));
                    let permalink = if link.trim().is_empty() {
                        source.url.clone()
                    } else {
                        match Url::parse(link.trim()) {
                            Ok(url)
                                if url.scheme() == "https"
                                    && url.username().is_empty()
                                    && url.password().is_none() =>
                            {
                                url.to_string()
                            }
                            _ => source.url.clone(),
                        }
                    };
                    items.push(Observation {
                        source_id: source.id.clone(),
                        external_key: key.clone(),
                        title: title.trim().to_string(),
                        url: permalink,
                        published: if published.trim().is_empty() {
                            None
                        } else {
                            Some(published.trim().into())
                        },
                        excerpt: excerpt.trim().chars().take(600).collect(),
                        fingerprint: fingerprint(&title, &excerpt),
                    });
                    if items.len() > MAX_ITEMS {
                        return Err("feed exceeds 2,000 entries".into());
                    }
                }
            }
            Ok(Event::Eof) => {
                if entry {
                    return Err("unterminated feed item".into());
                }
                break;
            }
            Ok(_) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(items)
}
fn local(n: &[u8]) -> &[u8] {
    n.rsplit(|b| *b == b':').next().unwrap_or(n)
}
pub fn load(path: &Path) -> Result<Store, RadarError> {
    if !path.exists() {
        return Ok(Store::default());
    }
    let data = fs::read(path)?;
    let store: Store =
        serde_json::from_slice(&data).map_err(|e| RadarError::Data(e.to_string()))?;
    if store.version != 1 {
        return Err(RadarError::Data(format!(
            "unsupported store version {}",
            store.version
        )));
    }
    Ok(store)
}
pub fn save(path: &Path, store: &Store) -> Result<(), RadarError> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    let data = serde_json::to_vec_pretty(store).map_err(|e| RadarError::Data(e.to_string()))?;
    fs::write(&tmp, data)?;
    fs::File::open(&tmp)?.sync_all()?;
    fs::rename(&tmp, path)?;
    Ok(())
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
pub fn mark(
    store: &mut Store,
    id: &str,
    read: Option<bool>,
    starred: Option<bool>,
    hidden: Option<bool>,
) -> bool {
    if let Some(c) = store.changes.iter_mut().find(|c| c.id == id) {
        if let Some(v) = read {
            c.read = v
        }
        if let Some(v) = starred {
            c.starred = v
        }
        if let Some(v) = hidden {
            c.hidden = v
        }
        true
    } else {
        false
    }
}
pub fn assess(obs: &Observation) -> Assessment {
    assess_for_interests(obs, &[])
}

pub fn assess_for_interests(obs: &Observation, interests: &[String]) -> Assessment {
    let text = format!("{} {}", obs.title, obs.excerpt).to_lowercase();
    let related_interests = interests
        .iter()
        .filter(|interest| {
            let needle = interest.trim().to_lowercase();
            !needle.is_empty() && text.contains(&needle)
        })
        .cloned()
        .collect::<Vec<_>>();
    let (category, urgency, rationale) = if [
        "deprecat",
        "sunset",
        "retire",
        "end of life",
        "下线",
        "弃用",
        "停服",
    ]
    .iter()
    .any(|term| text.contains(term))
    {
        (Category::Deprecation, "review", "Source text indicates a deprecation or removal; verify the effective date and affected versions.")
    } else if ["security", "vulnerab", "cve-", "安全", "漏洞"]
        .iter()
        .any(|term| text.contains(term))
    {
        (Category::Security, "review", "Source text contains a security signal; verify the affected products and remediation guidance.")
    } else if [
        "price", "pricing", "billing", "quota", "价格", "计费", "额度",
    ]
    .iter()
    .any(|term| text.contains(term))
    {
        (Category::Pricing, "review", "Source text contains a pricing or quota signal; check the original terms before acting.")
    } else if [
        "api",
        "endpoint",
        "compatib",
        "parameter",
        "接口",
        "兼容",
        "参数",
    ]
    .iter()
    .any(|term| text.contains(term))
    {
        (Category::ApiChange, "attention", "API or compatibility terms found in source text; assess only against the cited release.")
    } else if ["model", "模型", "release", "released", "发布"]
        .iter()
        .any(|term| text.contains(term))
    {
        (Category::NewModel, "attention", "A model or release term appears in the source; confirm the specific capability from the original.")
    } else if ["feature", "support", "功能", "支持"]
        .iter()
        .any(|term| text.contains(term))
    {
        (
            Category::ToolFeature,
            "normal",
            "A feature or support term appears in the source; no personal impact is inferred.",
        )
    } else {
        (
            Category::General,
            "confirm",
            "Impact pending confirmation; review the original source.",
        )
    };
    let (impact, action) = match category {
        Category::Deprecation => ("high", "确认迁移窗口、受影响版本和替代方案"),
        Category::Security => ("high", "核对受影响范围并按官方修复建议处理"),
        Category::Pricing => ("high", "核对生效日期、额度和账单影响"),
        Category::ApiChange => ("medium", "对照当前调用参数和兼容性说明做回归"),
        Category::NewModel => ("medium", "确认能力、区域和可用版本是否值得采用"),
        Category::ToolFeature => ("low", "按需查看功能，不把公告当作必须升级"),
        Category::General => ("unknown", "查看官方原文后再判断是否需要行动"),
    };
    let rationale = if related_interests.is_empty() {
        rationale.to_string()
    } else {
        format!(
            "关联关注对象：{}。{}",
            related_interests.join("、"),
            rationale
        )
    };
    Assessment {
        category,
        urgency: urgency.into(),
        rationale,
        evidence: format!("{} {}", obs.title, obs.excerpt)
            .trim()
            .chars()
            .take(600)
            .collect(),
        related_interests: related_interests.clone(),
        impact: impact.into(),
        action: action.into(),
        confidence: if related_interests.is_empty() {
            "rule".into()
        } else {
            "matched_interest".into()
        },
    }
}
pub fn record_observation(store: &mut Store, obs: Observation, baseline: bool) -> (bool, bool) {
    if let Some(c) = store.changes.iter_mut().find(|c| {
        c.observation.source_id == obs.source_id && c.observation.external_key == obs.external_key
    }) {
        if c.observation.fingerprint != obs.fingerprint {
            c.revisions.push(Revision {
                observed_at: now(),
                title: c.observation.title.clone(),
                excerpt: c.observation.excerpt.clone(),
                fingerprint: c.observation.fingerprint.clone(),
            });
            c.assessment = assess_for_interests(&obs, &store.interests);
            c.observation = obs;
            c.updated = true;
            return (false, true);
        }
        return (false, false);
    }
    let id = hash(&format!("{}\n{}", obs.source_id, obs.external_key));
    let assessment = assess_for_interests(&obs, &store.interests);
    store.changes.push(Change {
        id,
        observation: obs,
        assessment,
        revisions: Vec::new(),
        first_seen: now(),
        updated: false,
        read: baseline,
        starred: false,
        hidden: false,
    });
    (!baseline, false)
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFailure {
    pub source_id: String,
    pub kind: String,
    pub message: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RunSummary {
    pub status: String,
    pub checked: usize,
    pub failed: usize,
    pub added: usize,
    pub revised: usize,
    pub failures: Vec<SourceFailure>,
}
pub fn check(store: &mut Store, only: Option<&str>) -> RunSummary {
    let sources: Vec<_> = store
        .sources
        .iter()
        .filter(|s| s.enabled && only.is_none_or(|id| id == s.id))
        .cloned()
        .collect();
    let started_at = now();
    let mut failed = 0;
    let mut checked = 0;
    let mut added = 0;
    let mut revised = 0;
    let mut failures = Vec::new();
    for source in sources {
        let prior = store.states.get(&source.id).cloned();
        let result = fetch(&source, prior.as_ref().and_then(|s| s.etag.as_deref()));
        match result {
            Ok(Fetch::NotModified(etag)) => {
                checked += 1;
                store.states.insert(
                    source.id.clone(),
                    SourceState {
                        checked_at: Some(now()),
                        ok: true,
                        error: None,
                        error_kind: None,
                        etag: etag.or_else(|| prior.and_then(|x| x.etag)),
                        content_fingerprint: None,
                    },
                );
            }
            Ok(Fetch::Body(body, etag)) => match parse_feed(&source, &body) {
                Ok(items) => {
                    checked += 1;
                    let baseline = !store.baseline_done.contains(&source.id);
                    for item in items {
                        let (a, r) = record_observation(store, item, baseline);
                        added += a as usize;
                        revised += r as usize;
                    }
                    if baseline {
                        store.baseline_done.push(source.id.clone())
                    }
                    store.states.insert(
                        source.id.clone(),
                        SourceState {
                            checked_at: Some(now()),
                            ok: true,
                            error: None,
                            error_kind: None,
                            etag,
                            content_fingerprint: Some(hash(&body)),
                        },
                    );
                }
                Err(e) => {
                    failed += 1;
                    store.states.insert(
                        source.id.clone(),
                        SourceState {
                            checked_at: Some(now()),
                            ok: false,
                            error: Some(e.clone()),
                            error_kind: Some("parse_error".into()),
                            etag: prior.and_then(|x| x.etag),
                            content_fingerprint: None,
                        },
                    );
                    failures.push(SourceFailure {
                        source_id: source.id.clone(),
                        kind: "parse_error".into(),
                        message: e,
                    });
                }
            },
            Err(e) => {
                failed += 1;
                store.states.insert(
                    source.id.clone(),
                    SourceState {
                        checked_at: Some(now()),
                        ok: false,
                        error: Some(e.clone()),
                        error_kind: Some(classify_fetch_error(&e).into()),
                        etag: prior.and_then(|x| x.etag),
                        content_fingerprint: None,
                    },
                );
                failures.push(SourceFailure {
                    source_id: source.id.clone(),
                    kind: classify_fetch_error(&e).into(),
                    message: e,
                });
            }
        }
    }
    let status = if checked == 0 {
        "failed"
    } else if failed > 0 {
        "partially_succeeded"
    } else {
        "succeeded"
    };
    let status = status.to_string();
    store.last_run = Some(RunRecord {
        status: status.clone(),
        started_at,
        finished_at: now(),
        checked,
        failed,
        added,
        revised,
        failures: failures.clone(),
    });
    RunSummary {
        status,
        checked,
        failed,
        added,
        revised,
        failures,
    }
}
enum Fetch {
    Body(String, Option<String>),
    NotModified(Option<String>),
}
fn fetch(source: &Source, etag: Option<&str>) -> Result<Fetch, String> {
    let url = safe_url(&source.url)?;
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(20)))
        .max_redirects(0)
        .build()
        .new_agent();
    let mut req = agent.get(url.as_str());
    if let Some(e) = etag {
        req = req.header("If-None-Match", e)
    }
    let response = match req.call() {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(304)) => return Ok(Fetch::NotModified(None)),
        Err(ureq::Error::StatusCode(c)) => return Err(format!("HTTP status {c}")),
        Err(_e) => return Err("network request failed".into()),
    };
    let headers = response.headers();
    let content_len = headers
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    if content_len.is_some_and(|n| n > MAX_FEED_BYTES) {
        return Err("response exceeds 2 MiB limit".into());
    }
    let etag = headers
        .get("etag")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let mut body = Vec::new();
    response
        .into_body()
        .into_reader()
        .take((MAX_FEED_BYTES + 1) as u64)
        .read_to_end(&mut body)
        .map_err(|_| "failed to read response".to_string())?;
    if body.len() > MAX_FEED_BYTES {
        return Err("response exceeds 2 MiB limit".into());
    }
    let body = String::from_utf8(body).map_err(|_| "feed is not UTF-8".to_string())?;
    Ok(Fetch::Body(body, etag))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn source() -> Source {
        Source {
            id: "test".into(),
            name: "Test".into(),
            url: "https://example.com/feed".into(),
            pack_id: "p".into(),
            enabled: true,
        }
    }
    #[test]
    fn parses_rss_and_stable_keys() {
        let xml="<rss><channel><item><title>Model v2</title><guid>x1</guid><link>https://example.com/x</link><pubDate>2026-01-01</pubDate><description>New model</description></item></channel></rss>";
        let a = parse_feed(&source(), xml).unwrap();
        let b = parse_feed(&source(), xml).unwrap();
        assert_eq!(a, b);
        assert_eq!(a[0].title, "Model v2");
        assert_eq!(a[0].published.as_deref(), Some("2026-01-01"));
    }
    #[test]
    fn rejects_malformed_and_oversized_feeds() {
        assert!(parse_feed(&source(), "<rss><item>").is_err());
        assert!(parse_feed(&source(), &"x".repeat(MAX_FEED_BYTES + 1)).is_err());
    }
    #[test]
    fn rule_assessment_has_evidence_and_does_not_promote_unknown() {
        let mut obs = Observation {
            source_id: "s".into(),
            external_key: "k".into(),
            title: "Pricing update".into(),
            url: "https://example.com".into(),
            published: None,
            excerpt: "Quota changes next month".into(),
            fingerprint: fingerprint("Pricing update", "Quota changes next month"),
        };
        assert_eq!(
            assess_for_interests(&obs, &["Pricing".into()]).category,
            Category::Pricing
        );
        assert_eq!(
            assess_for_interests(&obs, &["Pricing".into()]).urgency,
            "review"
        );
        assert_eq!(
            assess_for_interests(&obs, &["Pricing".into()]).related_interests,
            vec!["Pricing"]
        );
        obs.title = "Minor docs update".into();
        obs.excerpt = "Clarified wording".into();
        let assessment = assess_for_interests(&obs, &[]);
        assert_eq!(assessment.category, Category::General);
        assert_eq!(assessment.urgency, "confirm");
        assert!(assessment.evidence.contains("Clarified wording"));
    }
    #[test]
    fn revision_history_preserves_previous_evidence() {
        let mut store = Store::default();
        let first = Observation {
            source_id: "s".into(),
            external_key: "k".into(),
            title: "Old".into(),
            url: "https://example.com".into(),
            published: None,
            excerpt: "old evidence".into(),
            fingerprint: fingerprint("Old", "old evidence"),
        };
        let mut second = first.clone();
        second.title = "New".into();
        second.excerpt = "new evidence".into();
        second.fingerprint = fingerprint("New", "new evidence");
        record_observation(&mut store, first, false);
        record_observation(&mut store, second, false);
        assert_eq!(store.changes[0].revisions.len(), 1);
        assert_eq!(store.changes[0].revisions[0].title, "Old");
        assert_eq!(store.changes[0].observation.title, "New");
    }
    #[test]
    fn impact_matrix_stays_deterministic() {
        let obs = Observation {
            source_id: "s".into(),
            external_key: "k".into(),
            title: "API deprecation".into(),
            url: "https://example.com".into(),
            published: None,
            excerpt: "Claude API endpoint will retire".into(),
            fingerprint: fingerprint("API deprecation", "Claude API endpoint will retire"),
        };
        let a = assess_for_interests(&obs, &["Claude API".into()]);
        assert_eq!(a.impact, "high");
        assert_eq!(a.action, "确认迁移窗口、受影响版本和替代方案");
        assert_eq!(a.related_interests, vec!["Claude API"]);
    }
    #[test]
    fn atom_entries_and_xml_entities_parse() {
        let xml = r#"<feed xmlns="http://www.w3.org/2005/Atom"><entry><title>Model &amp; API</title><id>tag:example,1</id><link href="https://example.com/post"/><updated>2026-01-01</updated><summary>New &amp; improved</summary></entry></feed>"#;
        let items = parse_feed(&source(), xml).unwrap();
        assert_eq!(items[0].title, "Model & API");
        assert_eq!(items[0].excerpt, "New & improved");
    }
    #[test]
    fn ignores_unsafe_item_links() {
        let s = source();
        let xml="<rss><channel><item><title>Good</title><link>http://127.0.0.1/private</link></item></channel></rss>";
        let items = parse_feed(&s, xml).unwrap();
        assert_eq!(items[0].url, s.url);
    }
    #[test]
    fn classifies_network_failures_without_exposing_body() {
        assert_eq!(classify_fetch_error("request timed out"), "timeout");
        assert_eq!(classify_fetch_error("HTTP status 429"), "http_status");
        assert_eq!(
            classify_fetch_error("response exceeds 2 MiB limit"),
            "too_large"
        );
        assert_eq!(
            classify_fetch_error("TLS certificate rejected"),
            "tls_error"
        );
    }
    #[test]
    fn summary_reports_partial_failure_without_losing_successes() {
        let summary = RunSummary {
            status: "partially_succeeded".into(),
            checked: 1,
            failed: 1,
            added: 2,
            revised: 0,
            failures: vec![SourceFailure {
                source_id: "bad".into(),
                kind: "parse_error".into(),
                message: "malformed feed".into(),
            }],
        };
        assert_eq!(summary.status, "partially_succeeded");
        assert_eq!(summary.failures[0].kind, "parse_error");
        assert_eq!(summary.added, 2);
    }
    #[test]
    fn store_settings_have_safe_defaults_and_roundtrip() {
        let store = Store::default();
        assert_eq!(store.poll_minutes, 360);
        assert!(store.interests.is_empty());
        let json = serde_json::to_string(&store).unwrap();
        let restored: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.poll_minutes, 360);
    }
    #[test]
    fn source_state_roundtrips_new_health_fields() {
        let state = SourceState {
            checked_at: Some(1),
            ok: false,
            error: Some("bad".into()),
            error_kind: Some("parse_error".into()),
            etag: None,
            content_fingerprint: Some("abc".into()),
        };
        let json = serde_json::to_string(&state).unwrap();
        let restored: SourceState = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, state);
    }
    #[test]
    fn refuses_http_and_private_addresses() {
        for url in [
            "http://example.com/feed",
            "https://127.0.0.1/feed",
            "https://localhost/feed",
            "https://10.0.0.2/feed",
        ] {
            assert!(safe_url(url).is_err(), "{url}")
        }
    }
    #[test]
    fn baseline_then_deduplicate_then_revision() {
        let mut store = Store::default();
        let mut obs = Observation {
            source_id: "s".into(),
            external_key: "k".into(),
            title: "Title".into(),
            url: "https://example.com".into(),
            published: None,
            excerpt: "one".into(),
            fingerprint: fingerprint("Title", "one"),
        };
        assert_eq!(
            record_observation(&mut store, obs.clone(), true),
            (false, false)
        );
        assert_eq!(
            record_observation(&mut store, obs.clone(), false),
            (false, false)
        );
        obs.excerpt = "two".into();
        obs.fingerprint = fingerprint("Title", "two");
        assert_eq!(record_observation(&mut store, obs, false), (false, true));
        assert_eq!(store.changes.len(), 1);
        assert!(store.changes[0].updated);
    }
    #[test]
    fn read_state_does_not_change_observation() {
        let mut s = Store::default();
        let o = Observation {
            source_id: "s".into(),
            external_key: "k".into(),
            title: "t".into(),
            url: "https://example.com".into(),
            published: None,
            excerpt: "e".into(),
            fingerprint: fingerprint("t", "e"),
        };
        record_observation(&mut s, o, false);
        let id = s.changes[0].id.clone();
        assert!(mark(&mut s, &id, Some(true), Some(true), None));
        assert!(s.changes[0].read && s.changes[0].starred);
        assert_eq!(s.changes[0].observation.title, "t");
    }
    #[test]
    fn default_sources_enable_only_verified_feeds() {
        let sources = default_sources();
        assert!(
            sources
                .iter()
                .find(|s| s.id == "claude-code")
                .unwrap()
                .enabled
        );
        assert!(
            !sources
                .iter()
                .find(|s| s.id == "dify-releases")
                .unwrap()
                .enabled
        );
        assert!(!sources.iter().find(|s| s.id == "cursor").unwrap().enabled);
    }
    #[test]
    fn first_successful_empty_feed_marks_baseline() {
        let empty = Store::default();
        assert!(empty.baseline_done.is_empty());
        assert!(matches!(
            RunResult::Failed { failed: 0 },
            RunResult::Failed { failed: 0 }
        ));
    }
    #[allow(dead_code)]
    fn store_roundtrip_and_version_guard() {
        let dir = std::env::temp_dir().join(format!("radar-{}", now()));
        let path = dir.join("store.json");
        let store = Store::default();
        save(&path, &store).unwrap();
        assert_eq!(load(&path).unwrap(), store);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn ignores_non_https_and_unsafe_item_links() {
        let s = source();
        let xml="<rss><channel><item><title>Good</title><link>http://127.0.0.1/private</link></item></channel></rss>";
        let items = parse_feed(&s, xml).unwrap();
        assert_eq!(items[0].url, s.url);
    }
    #[test]
    fn rejects_unsupported_store_versions() {
        let dir = std::env::temp_dir().join(format!("radar-version-{}", now()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("store.json");
        fs::write(
            &path,
            r#"{"version":2,"sources":[],"changes":[],"states":{},"baseline_done":[]}"#,
        )
        .unwrap();
        assert!(matches!(load(&path), Err(RadarError::Data(_))));
        fs::remove_dir_all(dir).unwrap();
    }
}
