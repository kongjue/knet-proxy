//! Traffic that went through the plugin, by host, exit, rule and device.
//! Kept in memory for 7 days in 10-minute slots that fold into hours after
//! 6 hours. Both the row count and the saved copy (tmpfs) are bounded.
//! Every day is also summed up with its busiest hosts. Those sums are kept for
//! 90 days on flash, one line per day, so long windows survive a reboot.
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::net::IpAddr;
use std::sync::Arc;

const SLOT: u64 = 600;
const HOUR: u64 = 3600;
const FINE: u64 = 6 * HOUR;
const KEEP: u64 = 7 * 24 * HOUR;
const DAY: u64 = 24 * HOUR;
const KEEP_DAYS: usize = 90;
const DAY_HOSTS: usize = 100;
/// Days follow the clock in China; the router itself runs on UTC.
const ZONE: u64 = 8 * HOUR;
const MAX_ROWS: usize = 20_000;
const MAX_SLOT_ROWS: usize = 600;
const RATE_SECS: u64 = 15;
const RATE_POINTS: usize = 240;
const TOP_HOSTS: usize = 200;
const OTHER: &str = "其他";
/// The router starts in 1970 until its clock is set.
const CLOCK_FLOOR: u64 = 1_750_000_000;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    client: IpAddr,
    host: Arc<str>,
    node: Arc<str>,
    rule: Arc<str>,
}

#[derive(Clone, Copy, Default)]
struct Sum {
    up: u64,
    down: u64,
    n: u64,
    last: u64,
}

impl Sum {
    fn add(&mut self, o: Sum) {
        self.up += o.up;
        self.down += o.down;
        self.n += o.n;
        self.last = self.last.max(o.last);
    }
}

struct Slot {
    at: u64,
    secs: u64,
    rows: HashMap<Key, Sum>,
}

impl Slot {
    fn bytes(&self) -> u64 {
        self.rows.values().map(|v| v.up + v.down).sum()
    }
}

#[derive(Default)]
pub struct Stats {
    slots: VecDeque<Slot>, // oldest first
    days: VecDeque<Slot>,  // finished days, oldest first
    today: Option<Slot>,   // what this day carried before a reboot
    unsaved: Vec<String>,  // finished days still to be written to flash
    names: HashSet<Arc<str>>,
    since: u64,
    rate: VecDeque<(u64, u64, u64)>,
    mark: Option<(u64, u64, u64)>,
}

// at, secs, rows of client, host, node, rule, up, down, n, last
type SavedSlot = (u64, u64, Vec<(IpAddr, u32, u32, u32, u64, u64, u64, u64)>);

#[derive(Serialize, Deserialize)]
struct Saved {
    since: u64,
    names: Vec<String>,
    slots: Vec<SavedSlot>,
    rate: Vec<(u64, u64, u64)>,
    #[serde(default)]
    today: Option<SavedSlot>,
}

/// One day on flash.
#[derive(Serialize, Deserialize)]
struct SavedDay {
    names: Vec<String>,
    day: SavedSlot,
}

#[derive(Default)]
struct Names {
    ids: HashMap<Arc<str>, u32>,
    list: Vec<String>,
}

impl Names {
    fn id(&mut self, s: &Arc<str>) -> u32 {
        *self.ids.entry(s.clone()).or_insert_with(|| {
            self.list.push(s.to_string());
            self.list.len() as u32 - 1
        })
    }

    fn pack(&mut self, s: &Slot) -> SavedSlot {
        let row = |(k, v): (&Key, &Sum)| (k.client, self.id(&k.host), self.id(&k.node), self.id(&k.rule), v.up, v.down, v.n, v.last);
        (s.at, s.secs, s.rows.iter().map(row).collect())
    }
}

fn day_of(now: u64) -> u64 {
    ((now + ZONE) / DAY * DAY).saturating_sub(ZONE)
}

/// The first part of "GEOSITE,proxy → PROXY → node".
fn rule_name(rule: &str) -> &str {
    rule.split(" → ").next().unwrap_or(rule).trim()
}

impl Stats {
    fn name(&mut self, s: &str) -> Arc<str> {
        if let Some(n) = self.names.get(s) {
            return n.clone();
        }
        let n: Arc<str> = s.into();
        self.names.insert(n.clone());
        n
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add(&mut self, now: u64, client: IpAddr, host: &str, node: &str, rule: &str, up: u64, down: u64, conns: u64) {
        if now < CLOCK_FLOOR || (up | down | conns) == 0 {
            return;
        }
        if self.since == 0 {
            self.since = now;
        }
        let at = now - now % SLOT;
        if self.slots.back().is_none_or(|s| s.at + s.secs <= at) {
            self.roll(now);
            self.slots.push_back(Slot { at, secs: SLOT, rows: HashMap::new() });
        }
        let mut key = Key { client, host: self.name(host), node: self.name(node), rule: self.name(rule_name(rule)) };
        let slot = self.slots.back_mut().expect("slot just made");
        if slot.rows.len() >= MAX_SLOT_ROWS && !slot.rows.contains_key(&key) {
            key.host = OTHER.into();
        }
        slot.rows.entry(key).or_default().add(Sum { up, down, n: conns, last: now });
    }

    /// Drops what is too old and folds slots of a past hour into one.
    fn roll(&mut self, now: u64) {
        self.close_days(now);
        while self.slots.front().is_some_and(|s| s.at + s.secs + KEEP <= now) {
            self.slots.pop_front();
        }
        let old = std::mem::take(&mut self.slots);
        for s in old {
            let hour = s.at - s.at % HOUR;
            if hour + HOUR + FINE > now {
                self.slots.push_back(s);
                continue;
            }
            match self.slots.back_mut() {
                Some(b) if b.at == hour && b.secs == HOUR => {
                    for (k, v) in s.rows {
                        b.rows.entry(k).or_default().add(v);
                    }
                }
                _ => self.slots.push_back(Slot { at: hour, secs: HOUR, rows: s.rows }),
            }
        }
        while self.slots.len() > 1 && self.slots.iter().map(|s| s.rows.len()).sum::<usize>() > MAX_ROWS {
            self.slots.pop_front();
        }
        if let Some(first) = self.slots.front() {
            self.since = self.since.max(first.at);
        }
        self.names.retain(|n| Arc::strong_count(n) > 1);
    }

    /// Sums up one day, keeping its busiest hosts by name.
    fn day(&self, at: u64) -> Slot {
        let mut rows: HashMap<Key, Sum> = HashMap::new();
        let before = self.today.iter().filter(|s| s.at == at);
        for s in before.chain(self.slots.iter().filter(|s| day_of(s.at) == at)) {
            for (k, v) in &s.rows {
                rows.entry(k.clone()).or_default().add(*v);
            }
        }
        let mut hosts: HashMap<Arc<str>, u64> = HashMap::new();
        for (k, v) in &rows {
            *hosts.entry(k.host.clone()).or_default() += v.up + v.down;
        }
        let mut hosts: Vec<_> = hosts.into_iter().collect();
        hosts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let rest: HashSet<_> = hosts.into_iter().skip(DAY_HOSTS).map(|(h, _)| h).collect();
        if !rest.is_empty() {
            let other: Arc<str> = OTHER.into();
            for (mut k, v) in std::mem::take(&mut rows) {
                if rest.contains(&k.host) {
                    k.host = other.clone();
                }
                rows.entry(k).or_default().add(v);
            }
        }
        Slot { at, secs: DAY, rows }
    }

    fn close_days(&mut self, now: u64) {
        let current = day_of(now);
        let mut ended: Vec<u64> = self.slots.iter().chain(&self.today).map(|s| day_of(s.at)).collect();
        ended.sort_unstable();
        ended.dedup();
        let last = self.days.back().map_or(0, |d| d.at);
        for at in ended.into_iter().filter(|at| *at > last && *at < current) {
            let day = self.day(at);
            self.unsaved.extend(pack_day(&day));
            self.days.push_back(day);
        }
        while self.days.len() > KEEP_DAYS {
            self.days.pop_front();
        }
        self.today.take_if(|d| d.at != current);
    }

    /// The lines of days that ended, and the current day so far.
    pub fn flash_copy(&mut self, now: u64) -> (Vec<String>, Option<String>) {
        if now < CLOCK_FLOOR {
            return (Vec::new(), None);
        }
        self.close_days(now);
        let today = self.day(day_of(now));
        (std::mem::take(&mut self.unsaved), pack_day(&today).filter(|_| !today.rows.is_empty()))
    }

    /// Puts lines back that could not be written.
    pub fn keep_unsaved(&mut self, mut lines: Vec<String>) {
        lines.append(&mut self.unsaved);
        self.unsaved = lines;
    }

    /// Reads what flash_copy gave, after load(). Returns the days still wanted
    /// when the file has grown enough to be worth rewriting.
    pub fn load_days(&mut self, history: &str, today: &str) -> Option<String> {
        let lines: Vec<&str> = history.lines().collect();
        let keep = &lines[lines.len().saturating_sub(KEEP_DAYS)..];
        for line in keep {
            if let Some(day) = self.unpack_day(line).filter(|d| self.days.back().is_none_or(|b| b.at < d.at)) {
                self.days.push_back(day);
            }
        }
        // The copy in memory is newer whenever it survived.
        if self.slots.is_empty() && self.today.is_none() {
            self.today = self.unpack_day(today).filter(|d| self.days.back().is_none_or(|b| b.at < d.at));
        }
        (lines.len() > KEEP_DAYS + 30).then(|| keep.iter().flat_map(|l| [*l, "\n"]).collect())
    }

    fn unpack_day(&mut self, line: &str) -> Option<Slot> {
        let saved: SavedDay = serde_json::from_str(line).ok()?;
        let names: Vec<Arc<str>> = saved.names.iter().map(|n| self.name(n)).collect();
        Some(unpack(saved.day, &names)).filter(|d| d.secs == DAY && d.at == day_of(d.at))
    }

    /// Feeds the running totals; one rate point per 15 seconds.
    pub fn tick(&mut self, now: u64, up: u64, down: u64) {
        let Some((at, u, d)) = self.mark else {
            self.mark = Some((now, up, down));
            return;
        };
        // A clock that was just set must not make one giant or empty step.
        if now < at || now - at > 4 * RATE_SECS {
            self.mark = Some((now, up, down));
            return;
        }
        let secs = now - at;
        if secs < RATE_SECS {
            return;
        }
        if self.rate.len() >= RATE_POINTS {
            self.rate.pop_front();
        }
        self.rate.push_back((now, up.saturating_sub(u) / secs, down.saturating_sub(d) / secs));
        self.mark = Some((now, up, down));
    }

    pub fn report(&self, now: u64, window: &str) -> serde_json::Value {
        let (window, secs) = match window {
            "1h" => ("1h", HOUR),
            "6h" => ("6h", FINE),
            "7d" => ("7d", KEEP),
            "30d" => ("30d", 30 * DAY),
            "90d" => ("90d", 90 * DAY),
            _ => ("24h", DAY),
        };
        let long = secs > KEEP;
        let step = if long { DAY } else if secs <= FINE { SLOT } else { HOUR };
        let end = if long { day_of(now) + DAY } else { now - now % step + step };
        let start = end.saturating_sub(secs);
        // Long windows are made of whole days. Shorter ones use the finer slots,
        // and a day's sum only where a reboot has lost some of them.
        let today = long.then(|| self.day(day_of(now)));
        let mut parts: Vec<&Slot> = Vec::new();
        if let Some(today) = &today {
            parts.extend(self.days.iter().filter(|d| d.at < today.at));
            parts.push(today);
        } else {
            if secs == KEEP {
                parts.extend(self.days.iter().filter(|d| {
                    let kept: u64 = self.slots.iter().filter(|s| day_of(s.at) == d.at).map(Slot::bytes).sum();
                    d.at >= start && d.bytes() > kept
                }));
            }
            let summed = parts.len();
            let fine = self.slots.iter().filter(|s| !parts[..summed].iter().any(|d| d.at == day_of(s.at)));
            let fine: Vec<_> = fine.collect();
            parts.extend(fine);
            parts.extend(self.today.iter().filter(|_| secs >= DAY));
        }
        let count = (secs / step) as usize;
        let mut series = vec![(0u64, 0u64); count];
        let mut total = Sum::default();
        let mut hosts: HashMap<&str, (Sum, u64, &Key)> = HashMap::new();
        let mut nodes: HashMap<&str, Sum> = HashMap::new();
        let mut rules: HashMap<&str, Sum> = HashMap::new();
        let mut clients: HashMap<IpAddr, Sum> = HashMap::new();
        for s in parts.into_iter().filter(|s| s.at >= start && s.at < end) {
            for (k, v) in &s.rows {
                let point = &mut series[((s.at - start) / step) as usize];
                point.0 += v.up;
                point.1 += v.down;
                total.add(*v);
                nodes.entry(&k.node).or_default().add(*v);
                rules.entry(&k.rule).or_default().add(*v);
                clients.entry(k.client).or_default().add(*v);
                let bytes = v.up + v.down;
                let h = hosts.entry(&k.host).or_insert((Sum::default(), bytes, k));
                h.0.add(*v);
                // The exit and rule that carried most of a host stand for it.
                if bytes > h.1 {
                    (h.1, h.2) = (bytes, k);
                }
            }
        }
        let named = |m: HashMap<&str, Sum>| {
            let mut v: Vec<_> = m.into_iter().collect();
            v.sort_by(|a, b| (b.1.up + b.1.down).cmp(&(a.1.up + a.1.down)).then(a.0.cmp(b.0)));
            v.into_iter()
                .map(|(name, s)| serde_json::json!({"name": name, "up": s.up, "down": s.down, "n": s.n}))
                .collect::<Vec<_>>()
        };
        let mut clients: Vec<_> = clients.into_iter().collect();
        clients.sort_by_key(|(_, s)| std::cmp::Reverse(s.up + s.down));
        let mut hosts: Vec<_> = hosts.into_iter().collect();
        hosts.sort_by(|a, b| (b.1 .0.up + b.1 .0.down).cmp(&(a.1 .0.up + a.1 .0.down)).then(a.0.cmp(b.0)));
        let since = self.days.iter().chain(&self.today).map(|d| d.at).chain([self.since]).filter(|at| *at > 0).min().unwrap_or(0);
        serde_json::json!({
            "since": since * 1000,
            "window": window,
            "up": total.up, "down": total.down, "conns": total.n,
            "more": hosts.len().saturating_sub(TOP_HOSTS),
            "hosts": hosts.iter().take(TOP_HOSTS).map(|(h, (s, _, k))| serde_json::json!({
                "h": h, "node": &*k.node, "rule": &*k.rule,
                "up": s.up, "down": s.down, "n": s.n, "last": s.last * 1000,
            })).collect::<Vec<_>>(),
            "nodes": named(nodes),
            "rules": named(rules),
            "clients": clients.iter().map(|(ip, s)| serde_json::json!({
                "ip": ip, "up": s.up, "down": s.down, "n": s.n,
            })).collect::<Vec<_>>(),
            "series": series.iter().enumerate().map(|(i, (up, down))| serde_json::json!({
                "at": (start + i as u64 * step) * 1000, "up": up, "down": down,
            })).collect::<Vec<_>>(),
            "rate": self.rate.iter().map(|(at, up, down)| serde_json::json!({
                "at": at * 1000, "up": up, "down": down,
            })).collect::<Vec<_>>(),
        })
    }

    pub fn save(&self) -> Vec<u8> {
        let mut names = Names::default();
        let slots = self.slots.iter().map(|s| names.pack(s)).collect();
        let today = self.today.as_ref().map(|s| names.pack(s));
        let rate = self.rate.iter().copied().collect();
        serde_json::to_vec(&Saved { since: self.since, names: names.list, slots, rate, today }).unwrap_or_default()
    }

    /// Reads a saved copy; a damaged one gives an empty record.
    pub fn load(raw: &[u8]) -> Self {
        let mut out = Self::default();
        let Ok(saved) = serde_json::from_slice::<Saved>(raw) else {
            return out;
        };
        let names: Vec<Arc<str>> = saved.names.iter().map(|n| out.name(n)).collect();
        for slot in saved.slots {
            if matches!(slot.1, SLOT | HOUR) && out.slots.back().is_none_or(|b| b.at < slot.0) {
                out.slots.push_back(unpack(slot, &names));
            }
        }
        out.today = saved.today.map(|day| unpack(day, &names));
        out.since = saved.since;
        out.rate = saved.rate.into_iter().take(RATE_POINTS).collect();
        out
    }
}

fn pack_day(day: &Slot) -> Option<String> {
    let mut names = Names::default();
    let day = names.pack(day);
    serde_json::to_string(&SavedDay { names: names.list, day }).ok()
}

fn unpack((at, secs, rows): SavedSlot, names: &[Arc<str>]) -> Slot {
    let get = |i: u32| names.get(i as usize).cloned();
    let rows = rows
        .into_iter()
        .filter_map(|(client, h, n, r, up, down, conns, last)| {
            let key = Key { client, host: get(h)?, node: get(n)?, rule: get(r)? };
            Some((key, Sum { up, down, n: conns, last }))
        })
        .collect();
    Slot { at, secs, rows }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: u64 = 1_800_000_000; // a full hour
    fn ip(n: u8) -> IpAddr {
        IpAddr::from([192, 0, 2, n])
    }

    #[test]
    fn sums_by_host_node_rule_and_client() {
        let mut s = Stats::default();
        s.add(100, ip(1), "early", "A", "R", 1, 1, 1); // clock not set yet
        s.add(T, ip(1), "a.com", "A", "GEOSITE,proxy → PROXY → A", 10, 100, 1);
        s.add(T + 5, ip(2), "a.com", "B", "GEOSITE,proxy → PROXY → B", 1, 5, 1);
        s.add(T + 700, ip(1), "b.com", "DIRECT", "MATCH", 2, 20, 1);
        let r = s.report(T + 800, "1h");
        assert_eq!((r["up"].as_u64(), r["down"].as_u64(), r["conns"].as_u64()), (Some(13), Some(125), Some(3)));
        assert_eq!(r["hosts"][0]["h"], "a.com");
        assert_eq!(r["hosts"][0]["node"], "A");
        assert_eq!(r["hosts"][0]["down"], 105);
        assert_eq!(r["rules"][0]["name"], "GEOSITE,proxy");
        assert_eq!(r["clients"].as_array().unwrap().len(), 2);
        assert_eq!(r["series"].as_array().unwrap().len(), 6);
        assert_eq!(r["series"][5]["down"], 20);
        assert_eq!(r["since"], T * 1000);
    }

    #[test]
    fn old_slots_fold_into_hours_and_expire() {
        let mut s = Stats::default();
        for i in 0..6 {
            s.add(T + i * SLOT, ip(1), "a.com", "A", "R", 1, 0, 1);
        }
        s.add(T + 8 * HOUR, ip(1), "a.com", "A", "R", 1, 0, 1);
        assert_eq!(s.slots.len(), 2);
        assert_eq!((s.slots[0].at, s.slots[0].secs), (T, HOUR));
        assert_eq!(s.report(T + 8 * HOUR, "24h")["up"], 7);
        s.add(T + KEEP + 2 * HOUR, ip(1), "a.com", "A", "R", 1, 0, 1);
        assert_eq!(s.report(T + KEEP + 2 * HOUR, "7d")["up"], 2);
    }

    #[test]
    fn days_are_kept_on_flash_and_survive_a_reboot() {
        let noon = day_of(T) + 12 * HOUR;
        let mut s = Stats::default();
        let mut file = String::new();
        let mut today = None;
        for d in 0..100 {
            for i in 0..150 {
                s.add(noon + d * DAY, ip(1), &format!("h{i}.com"), "A", "R", 0, 1000 - i, 1);
            }
            let (lines, now) = s.flash_copy(noon + d * DAY + HOUR);
            assert_eq!(lines.len(), usize::from(d > 0));
            file.extend(lines.iter().flat_map(|l| [l.as_str(), "\n"]));
            today = now;
        }
        let each: u64 = (0..150).map(|i| 1000 - i).sum();
        let now = noon + 99 * DAY + HOUR;
        let total = |s: &Stats, w: &str| s.report(now, w)["down"].as_u64().unwrap();
        for (w, days) in [("24h", 1), ("7d", 7), ("30d", 30), ("90d", 90)] {
            assert_eq!(total(&s, w), days * each, "{w}");
        }
        assert_eq!(s.days.len(), KEEP_DAYS);
        assert_eq!(s.days[0].rows.len(), DAY_HOSTS + 1);
        assert_eq!(s.report(now, "30d")["series"].as_array().unwrap().len(), 30);
        assert!(file.len() / 99 < 9000, "{} bytes a day", file.len() / 99);

        // Power loss: only flash is left, with part of the current day.
        let mut back = Stats::default();
        assert_eq!(back.load_days(&file, &today.unwrap()), None);
        for (w, days) in [("24h", 1), ("7d", 7), ("30d", 30), ("90d", 90)] {
            assert_eq!(total(&back, w), days * each, "{w} after a reboot");
        }
        back.add(now, ip(1), "new.com", "A", "R", 0, 5, 1);
        assert_eq!(total(&back, "24h"), each + 5);
        assert_eq!(total(&back, "30d"), 30 * each + 5);
        // A plugin restart must not count the part before the reboot twice.
        let (_, today) = back.flash_copy(now);
        let mut again = Stats::load(&back.save());
        again.load_days(&file, &today.unwrap());
        assert_eq!(total(&again, "90d"), 90 * each + 5);
        // The split day closes complete, and the week uses its sum.
        let (lines, _) = again.flash_copy(now + DAY);
        assert_eq!(lines.len(), 1);
        assert_eq!(again.days.back().unwrap().bytes(), each + 5);
        again.add(now + DAY, ip(1), "new.com", "A", "R", 0, 7, 1);
        assert_eq!(again.report(now + DAY, "7d")["down"], 6 * each + 5 + 7);

        // A long file is trimmed; a damaged line costs only its own day.
        let long: String = std::iter::repeat_n("x\n", 40).chain([file.as_str()]).collect();
        let mut s = Stats::default();
        let kept = s.load_days(&long, "").unwrap();
        assert_eq!((kept.lines().count(), s.days.len()), (KEEP_DAYS, KEEP_DAYS));
        assert_eq!(s.report(600, "90d")["down"], 0, "clock not set");
    }

    #[test]
    fn rows_are_bounded_and_survive_a_restart() {
        let mut s = Stats::default();
        for i in 0..900 {
            s.add(T, ip(1), &format!("h{i}.com"), "A", "R", 1, 1, 1);
        }
        assert_eq!(s.slots[0].rows.len(), MAX_SLOT_ROWS + 1);
        s.tick(T, 0, 0);
        s.tick(T + 15, 150, 1500);
        let back = Stats::load(&s.save());
        assert_eq!(back.report(T, "24h"), s.report(T, "24h"));
        assert_eq!(back.report(T, "1h")["rate"][0]["down"], 100);
        assert!(Stats::load(b"broken").slots.is_empty());
    }
}
