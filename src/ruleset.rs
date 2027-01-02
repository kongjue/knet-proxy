//! Keeps the domain and IP rule sets current. The copies built into the binary
//! stay as the fallback, so routing never depends on a download.
use crate::config::DownloadOptions;
use crate::geosite::{catalog, DomainSet, GeoCatalog};
use crate::outbound::Outbound;
use crate::state::{AppState, IpCidrSet};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::future::Future;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

pub const GEOIP_CN: &str = "geoip-cn";
const RAW: &str = "https://raw.githubusercontent.com/MetaCubeX/meta-rules-dat/meta";
const CDN: &str = "https://cdn.jsdelivr.net/gh/MetaCubeX/meta-rules-dat@meta";
const FASTLY: &str = "https://fastly.jsdelivr.net/gh/MetaCubeX/meta-rules-dat@meta";
const INFO: &str = "info.json";
const HOUR: i64 = 3600;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Info {
    /// The last time a download changed the rules in use.
    pub updated_at: i64,
    /// The last complete check, whether or not anything had changed.
    pub checked_at: i64,
    pub counts: BTreeMap<String, usize>,
}

#[derive(Default)]
pub struct Progress {
    pub updating: bool,
    pub error: String,
    tried_at: i64,
}

#[derive(Deserialize)]
struct Locked {
    path: String,
    count: usize,
}

fn locked() -> BTreeMap<String, Locked> {
    let mut lock = GeoCatalog::lock_info();
    let ip = &mut lock["geoip"]["cn"];
    ip["count"] = ip["ranges"].take();
    let ip = ip.take();
    lock["sets"][GEOIP_CN] = ip;
    serde_json::from_value(lock["sets"].take()).unwrap_or_default()
}

pub fn read_info(dir: &Path) -> Info {
    std::fs::read(dir.join(INFO))
        .ok()
        .and_then(|raw| serde_json::from_slice(&raw).ok())
        .unwrap_or_default()
}

fn write(path: &Path, raw: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, raw)
        .and_then(|()| std::fs::rename(&tmp, path))
        .map_err(|e| format!("保存规则失败: {e}"))
}

/// Returns the number of entries of a set that is safe to use.
fn check(name: &str, raw: &[u8], built_in: usize) -> Result<usize, String> {
    let count = if name == GEOIP_CN {
        let set = IpCidrSet::from_mrs_zstd(raw)?;
        let has = |ip: &str| set.contains(ip.parse().unwrap());
        if !has("223.5.5.5") || has("8.8.8.8") {
            return Err("内容不对".into());
        }
        set.len()
    } else {
        let set = DomainSet::from_mrs_zstd(raw)?;
        let known = match name {
            "cn" => set.has("www.baidu.com") && !set.has("www.google.com"),
            "proxy" => set.has("github.com") && !set.has("www.baidu.com"),
            "ai" => set.has("api.openai.com") && !set.has("www.baidu.com"),
            "google" => set.has("www.google.com") && !set.has("www.baidu.com"),
            _ => true,
        };
        if !known || set.has("no-such-site-zz.com") {
            return Err("内容不对".into());
        }
        set.count
    };
    if count * 10 < built_in * 6 {
        return Err(format!("只有 {count} 条，比内置的 {built_in} 条少太多"));
    }
    Ok(count)
}

/// Downloads every set and switches to them together. Any failure keeps the
/// rules in use. Returns how many sets changed.
async fn update(
    cat: &GeoCatalog,
    dir: &Path,
    dns: SocketAddr,
    via: Option<&dyn Outbound>,
    now: i64,
) -> Result<usize, String> {
    let opts = DownloadOptions { follow_https: true, ..Default::default() };
    update_with(cat, dir, via.is_some(), now, |url, proxied| {
        let opts = opts.clone();
        async move {
            crate::sub::fetch_https(&url, &opts, dns, via.filter(|_| proxied))
                .await
                .map(|(raw, _)| raw)
        }
    })
    .await
}

async fn update_with<F, Fut>(
    cat: &GeoCatalog,
    dir: &Path,
    has_via: bool,
    now: i64,
    mut fetch: F,
) -> Result<usize, String>
where
    F: FnMut(String, bool) -> Fut,
    Fut: Future<Output = Result<Vec<u8>, String>>,
{
    std::fs::create_dir_all(dir).map_err(|e| format!("保存规则失败: {e}"))?;
    // Any of these can be unreachable for a while, so a failure moves on to the
    // next one and stays there. The CDN copies can be some hours older.
    let mut sources = Vec::new();
    if has_via {
        sources.extend([(RAW, true), (CDN, true), (RAW, true)]);
    }
    sources.extend([(FASTLY, false), (CDN, false)]);
    let mut source = 0;
    let mut info = Info { checked_at: now, ..read_info(dir) };
    let mut staged = Vec::new();
    for (name, set) in locked() {
        let mut errors = Vec::new();
        let raw = loop {
            let (base, proxied) = sources[source % sources.len()];
            let url = format!("{base}/{}", set.path);
            match fetch(url, proxied).await {
                Ok(raw) => break raw,
                Err(e) => errors.push(e.replace("订阅", "规则")),
            }
            source += 1;
            if errors.len() == sources.len() {
                errors.dedup();
                return Err(format!("下载 {name} 失败：{}", errors.join("；")));
            }
        };
        let count = check(&name, &raw, set.count).map_err(|e| format!("规则 {name} {e}"))?;
        info.counts.insert(name.clone(), count);
        if !cat.is_current(&name, &raw) {
            // Held on disk: all sets together would not fit the memory budget.
            write(&dir.join(format!("{name}.new")), &raw)?;
            staged.push(name);
        }
    }
    for name in &staged {
        std::fs::rename(dir.join(format!("{name}.new")), dir.join(format!("{name}.mrs")))
            .map_err(|e| format!("保存规则失败: {e}"))?;
    }
    if !staged.is_empty() {
        info.updated_at = now;
        cat.reload();
    }
    write(&dir.join(INFO), &serde_json::to_vec(&info).unwrap_or_default())?;
    Ok(staged.len())
}

/// Once a night around 5:00 in China, or as soon as a night was missed.
fn due(now: i64, checked: i64, tried: i64) -> bool {
    let age = now - checked;
    let night = (4..6).contains(&((now / HOUR + 8) % 24));
    now - tried >= HOUR && (age >= 36 * HOUR || (age >= 20 * HOUR && night))
}

impl AppState {
    pub fn rule_sets_json(&self) -> serde_json::Value {
        let info = catalog().dir().map(|d| read_info(&d)).unwrap_or_default();
        let cloud = info.updated_at > 0;
        let mut out = GeoCatalog::lock_info();
        if cloud {
            for (name, count) in info.counts.iter().filter(|(name, _)| *name != GEOIP_CN) {
                out["sets"][name]["count"] = (*count).into();
            }
        }
        let progress = self.rule_sets.lock().unwrap();
        out["source"] = if cloud { "cloud" } else { "builtin" }.into();
        out["updated_at"] = info.updated_at.into();
        out["checked_at"] = info.checked_at.into();
        out["updating"] = progress.updating.into();
        out["error"] = progress.error.clone().into();
        out["auto"] = self.config.read().unwrap().rules.geo_auto_update.into();
        out
    }

    /// Starts one update in the background. False when one is running.
    pub fn start_rule_update(self: &Arc<Self>) -> bool {
        let Some(dir) = catalog().dir() else { return false };
        let now = crate::telemetry::wall_secs() as i64;
        {
            let mut p = self.rule_sets.lock().unwrap();
            if std::mem::replace(&mut p.updating, true) {
                return false;
            }
            p.tried_at = now;
        }
        let state = self.clone();
        tokio::spawn(async move {
            let via = {
                let cfg = state.config.read().unwrap();
                let (ob, _) = state.engine.proxies().resolve(&cfg.default_group, "");
                (cfg.enabled && !matches!(ob.kind(), "direct" | "reject" | "reject-drop")).then_some(ob)
            };
            let result = state
                .engine
                .with_roots(update(catalog(), &dir, state.upstream_dns, via.as_deref(), now))
                .await;
            let mut p = state.rule_sets.lock().unwrap();
            p.updating = false;
            p.error.clear();
            match result {
                Ok(0) => {}
                Ok(n) => {
                    state.reload_geoip();
                    state.engine.telemetry().log("切换", "规则更新", &format!("已更新 {n} 组云端规则"));
                }
                Err(e) => {
                    state.engine.telemetry().log("警告", "规则更新", &format!("{e}，继续使用现有规则"));
                    p.error = e;
                }
            }
        });
        true
    }

    pub fn schedule_rule_update(self: &Arc<Self>) {
        {
            let cfg = self.config.read().unwrap();
            if !cfg.enabled || !cfg.rules.geo_auto_update {
                return;
            }
        }
        let Some(dir) = catalog().dir() else { return };
        let tried = self.rule_sets.lock().unwrap().tried_at;
        if due(crate::telemetry::wall_secs() as i64, read_info(&dir).checked_at, tried) {
            self.start_rule_update();
        }
    }

    /// Back to the built-in sets, and stays there until updates are turned on.
    pub async fn reset_rule_sets(self: &Arc<Self>) -> Result<(), String> {
        if self.rule_sets.lock().unwrap().updating {
            return Err("正在更新规则，请稍后再试".into());
        }
        let mut cfg = self.config.read().unwrap().clone();
        cfg.rules.geo_auto_update = false;
        self.apply_config(cfg, true).await?;
        if let Some(dir) = catalog().dir() {
            for name in locked().keys() {
                let _ = std::fs::remove_file(dir.join(format!("{name}.mrs")));
            }
            let _ = std::fs::remove_file(dir.join(INFO));
        }
        self.rule_sets.lock().unwrap().error.clear();
        catalog().reload();
        self.reload_geoip();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geosite::embedded_mrs_bytes;
    use std::collections::HashMap;

    fn responses() -> HashMap<String, Vec<u8>> {
        locked()
            .into_iter()
            .map(|(name, set)| {
                let url = format!("{FASTLY}/{}", set.path);
                (url, embedded_mrs_bytes(&name).unwrap().to_vec())
            })
            .collect()
    }

    async fn run(cat: &GeoCatalog, web: HashMap<String, Vec<u8>>, now: i64) -> Result<usize, String> {
        update_with(cat, &cat.dir().unwrap(), false, now, |url, _| {
            let res = web
                .get(&url)
                .cloned()
                .ok_or_else(|| format!("mock 404: {url}"));
            async move { res }
        })
        .await
    }

    #[tokio::test]
    async fn update_is_all_or_nothing_and_keeps_a_fallback() {
        let dir = std::env::temp_dir().join(format!("rules-{}", rand::random::<u64>()));
        let cat = GeoCatalog::new();
        cat.set_dir(dir.clone());
        assert_eq!(locked().len(), 14);
        // The CDN serves what is built in: checked, but nothing to store.
        assert_eq!(run(&cat, responses(), 100).await, Ok(0));
        assert_eq!((read_info(&dir).checked_at, read_info(&dir).updated_at), (100, 0));

        // A new "chat" set, recognisable because it is really the YouTube one.
        let chat = locked()["chat"].path.clone();
        let chat_url = responses().into_keys().find(|u| u.ends_with(&chat)).unwrap();
        let cn_url = responses().into_keys().find(|u| u.ends_with("geosite/cn.mrs")).unwrap();
        let mut web = responses();
        web.insert(chat_url, embedded_mrs_bytes("youtube").unwrap().to_vec());

        // Not switched while another set is missing, damaged, wrong or too small.
        assert!(!cat.has("chat", "www.youtube.com"));
        for bad in [None, Some(vec![1; 900]), Some(embedded_mrs_bytes("google").unwrap().to_vec()), Some(embedded_mrs_bytes("cn").unwrap()[..200_000].to_vec())] {
            let mut web = web.clone();
            match bad {
                Some(raw) => web.insert(cn_url.clone(), raw),
                None => web.remove(&cn_url),
            };
            assert!(run(&cat, web, 200).await.is_err());
            assert!(!cat.has("chat", "www.youtube.com") && cat.has("cn", "www.baidu.com"));
            assert_eq!(read_info(&dir).checked_at, 100);
        }
        assert!(check("ai", embedded_mrs_bytes("ai").unwrap(), 1000).is_err());

        assert_eq!(run(&cat, web.clone(), 300).await, Ok(1));
        assert!(cat.has("chat", "www.youtube.com"));
        assert_eq!(run(&cat, web, 400).await, Ok(0));
        assert_eq!((read_info(&dir).checked_at, read_info(&dir).updated_at), (400, 300));

        // A file damaged on flash falls back to the built-in copy.
        std::fs::write(dir.join("chat.mrs"), b"broken").unwrap();
        cat.reload();
        assert!(cat.get("chat").is_some() && !cat.has("chat", "www.youtube.com"));
    }

    #[test]
    fn checks_run_at_night_and_catch_up() {
        let five = 21 * HOUR + 400 * 24 * HOUR; // 05:00 in China
        assert!(due(five, five - 24 * HOUR, 0));
        assert!(!due(five, five - 2 * HOUR, 0));
        assert!(!due(five + 8 * HOUR, five - 24 * HOUR, 0));
        assert!(due(five + 13 * HOUR, five - 24 * HOUR, 0));
        assert!(!due(five, 0, five - HOUR / 2));
        assert!(!due(600, 0, 0), "clock not set yet");
    }
}
