#![forbid(unsafe_code)]
//! `tab-core` — Pure-Rust configuration, placeholder, animation, sorting, and packet-diff
//! engine for `beichen-tab`.

use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};

/// Default YAML configuration written when `plugins/tab/config.yml` is absent.
pub const DEFAULT_CONFIG: &str = r#"# beichen-tab configuration
header-footer:
  enabled: true
  update-interval-ticks: 20
  frames:
    - duration-ticks: 60
      header:
        - "<gradient:#ff5555:#ffaa00><bold>Server Network</bold></gradient>"
        - "<gray>Online: <white>%online%</white>/<white>%max_players%</white> | TPS: <green>%tps%</green></gray>"
      footer:
        - "<gray>World: <yellow>%world%</yellow> | Ping: <aqua>%ping%ms</aqua></gray>"
    - duration-ticks: 60
      header:
        - "<gradient:#ffaa00:#ff5555><bold>Server Network</bold></gradient>"
        - "<gray>Online: <white>%online%</white>/<white>%max_players%</white> | TPS: <green>%tps%</green></gray>"
      footer:
        - "<gray>Position: <white>%x%, %y%, %z%</white> | Group: <gold>%group%</gold></gray>"

nametags:
  enabled: true
  default-visibility: always
  sort-order:
    - owner
    - admin
    - mod
    - vip
    - default
  hide-nametags-in-worlds: []
  groups:
    owner:
      prefix: "<red><bold>[Owner]</bold></red> "
      color: red
      weight: 100
      nametag-visibility: always
    admin:
      prefix: "<red>[Admin]</red> "
      color: red
      weight: 80
      nametag-visibility: always
    mod:
      prefix: "<blue>[Mod]</blue> "
      color: blue
      weight: 60
      nametag-visibility: always
    vip:
      prefix: "<gold>[VIP]</gold> "
      color: gold
      weight: 40
      nametag-visibility: always
    default:
      prefix: ""
      color: white
      weight: 10
      nametag-visibility: always

scoreboards:
  enabled: true
  update-interval-ticks: 20
  default-enabled: true
  boards:
    default:
      priority: 0
      title: "<gold><bold>SERVER</bold></gold>"
      lines:
        - "<gray>Player: || <white>%player%</white>"
        - "<gray>Rank: || <yellow>%group%</yellow>"
        - "<gray>World: || <aqua>%world%</aqua>"
        - ""
        - "<gray>Online: || <green>%online%/%max_players%</green>"
        - "<gray>TPS: || <green>%tps%</green>"
        - "<gray>Ping: || <aqua>%ping%ms</aqua>"

bossbars:
  enabled: false
  update-interval-ticks: 20
  default-enabled: true
  bars:
    welcome:
      text: "<gold>Welcome, <white>%player%</white> | TPS: <green>%tps%</green></gold>"
      color: yellow
      style: solid
      progress: "tps"
"#;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct TabConfig {
    pub header_footer: HeaderFooterConfig,
    pub nametags: NametagsConfig,
    pub scoreboards: ScoreboardsConfig,
    pub bossbars: BossbarsConfig,
}

impl TabConfig {
    pub fn from_yaml(raw: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(raw)
    }

    /// Parse the built-in default YAML configuration (safe fallback to empty defaults).
    pub fn builtin_default() -> Self {
        Self::from_yaml(DEFAULT_CONFIG).unwrap_or_default()
    }

    /// Shortest positive refresh interval (in ticks) across enabled subsystems, clamped to `>= 5`.
    pub fn tick_interval(&self) -> u32 {
        let mut min_iv = u32::MAX;
        if self.header_footer.enabled {
            min_iv = min_iv.min(self.header_footer.update_interval_ticks.max(5));
        }
        if self.scoreboards.enabled {
            min_iv = min_iv.min(self.scoreboards.update_interval_ticks.max(5));
        }
        if self.bossbars.enabled {
            min_iv = min_iv.min(self.bossbars.update_interval_ticks.max(5));
        }
        if min_iv == u32::MAX {
            20
        } else {
            min_iv
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct HeaderFooterFrame {
    pub duration_ticks: u32,
    pub header: Vec<String>,
    pub footer: Vec<String>,
}

impl Default for HeaderFooterFrame {
    fn default() -> Self {
        Self {
            duration_ticks: 60,
            header: Vec::new(),
            footer: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct HeaderFooterConfig {
    pub enabled: bool,
    pub update_interval_ticks: u32,
    pub frames: Vec<HeaderFooterFrame>,
    pub per_world: BTreeMap<String, Vec<HeaderFooterFrame>>,
}

impl Default for HeaderFooterConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            update_interval_ticks: 20,
            frames: Vec::new(),
            per_world: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum NametagVis {
    Always,
    Never,
    ForOtherTeams,
}

impl NametagVis {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "never" | "hide" | "hidden" | "false" => Self::Never,
            "for-other-teams" | "hide-for-other-teams" | "team" => Self::ForOtherTeams,
            _ => Self::Always,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct GroupStyle {
    pub prefix: Option<String>,
    pub suffix: Option<String>,
    pub tab_format: Option<String>,
    pub color: Option<String>,
    pub weight: Option<i32>,
    pub nametag_visibility: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct NametagsConfig {
    pub enabled: bool,
    pub default_visibility: String,
    pub sort_order: Vec<String>,
    pub hide_nametags_in_worlds: Vec<String>,
    pub groups: BTreeMap<String, GroupStyle>,
}

impl Default for NametagsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            default_visibility: "always".to_string(),
            sort_order: Vec::new(),
            hide_nametags_in_worlds: Vec::new(),
            groups: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ScoreboardDef {
    pub priority: i32,
    pub title: String,
    pub lines: Vec<String>,
    pub worlds: Vec<String>,
    pub groups: Vec<String>,
    pub permission: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ScoreboardsConfig {
    pub enabled: bool,
    pub update_interval_ticks: u32,
    pub default_enabled: bool,
    pub boards: BTreeMap<String, ScoreboardDef>,
}

impl Default for ScoreboardsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            update_interval_ticks: 20,
            default_enabled: true,
            boards: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct BossbarDef {
    pub text: String,
    pub frames: Vec<String>,
    pub color: String,
    pub style: String,
    pub progress: String,
    pub worlds: Vec<String>,
    pub permission: Option<String>,
}

impl Default for BossbarDef {
    fn default() -> Self {
        Self {
            text: String::new(),
            frames: Vec::new(),
            color: "yellow".to_string(),
            style: "solid".to_string(),
            progress: "1.0".to_string(),
            worlds: Vec::new(),
            permission: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct BossbarsConfig {
    pub enabled: bool,
    pub update_interval_ticks: u32,
    pub default_enabled: bool,
    pub bars: BTreeMap<String, BossbarDef>,
}

impl Default for BossbarsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            update_interval_ticks: 20,
            default_enabled: true,
            bars: BTreeMap::new(),
        }
    }
}

/// Snapshot of placeholder inputs for one player during a refresh cycle.
#[derive(Debug, Clone)]
pub struct PlaceholderContext {
    pub player: String,
    pub world: String,
    pub online: usize,
    pub max_players: i32,
    pub tps: f64,
    pub ping: i32,
    pub group: String,
    pub prefix: String,
    pub suffix: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub health: f32,
    pub max_health: f32,
}

impl Default for PlaceholderContext {
    fn default() -> Self {
        Self {
            player: String::new(),
            world: "minecraft:overworld".to_string(),
            online: 0,
            max_players: 20,
            tps: 20.0,
            ping: 0,
            group: "default".to_string(),
            prefix: String::new(),
            suffix: String::new(),
            x: 0,
            y: 64,
            z: 0,
            health: 20.0,
            max_health: 20.0,
        }
    }
}

/// Expand built-in `%...%` placeholders in a single pass.
/// Fast-paths strings containing no `%` with zero intermediate allocations.
pub fn expand_placeholders(template: &str, ctx: &PlaceholderContext) -> String {
    if !template.contains('%') {
        return template.to_string();
    }
    let mut out = String::with_capacity(template.len() + 16);
    let bytes = template.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if let Some(rel_end) = template[i + 1..].find('%') {
                let end = i + 1 + rel_end;
                let key = &template[i + 1..end];
                let replaced = match key {
                    "player" => Some(ctx.player.as_str()),
                    "world" => Some(short_world_name(&ctx.world)),
                    "world_id" => Some(ctx.world.as_str()),
                    "group" => Some(ctx.group.as_str()),
                    "prefix" => Some(ctx.prefix.as_str()),
                    "suffix" => Some(ctx.suffix.as_str()),
                    _ => None,
                };
                if let Some(val) = replaced {
                    out.push_str(val);
                    i = end + 1;
                    continue;
                }
                match key {
                    "online" => {
                        out.push_str(&ctx.online.to_string());
                        i = end + 1;
                        continue;
                    }
                    "max_players" => {
                        out.push_str(&ctx.max_players.to_string());
                        i = end + 1;
                        continue;
                    }
                    "tps" => {
                        let clamped = if ctx.tps.is_finite() {
                            ctx.tps.clamp(0.0, 20.0)
                        } else {
                            20.0
                        };
                        out.push_str(&format!("{clamped:.1}"));
                        i = end + 1;
                        continue;
                    }
                    "ping" => {
                        out.push_str(&ctx.ping.max(0).to_string());
                        i = end + 1;
                        continue;
                    }
                    "x" => {
                        out.push_str(&ctx.x.to_string());
                        i = end + 1;
                        continue;
                    }
                    "y" => {
                        out.push_str(&ctx.y.to_string());
                        i = end + 1;
                        continue;
                    }
                    "z" => {
                        out.push_str(&ctx.z.to_string());
                        i = end + 1;
                        continue;
                    }
                    "health" => {
                        out.push_str(&format!("{:.1}", ctx.health.max(0.0)));
                        i = end + 1;
                        continue;
                    }
                    "max_health" => {
                        out.push_str(&format!("{:.1}", ctx.max_health.max(1.0)));
                        i = end + 1;
                        continue;
                    }
                    _ => {}
                }
            }
        }
        let ch = template[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Strip `minecraft:` prefix for cleaner player-facing world display.
pub fn short_world_name(world_id: &str) -> &str {
    world_id.strip_prefix("minecraft:").unwrap_or(world_id)
}

/// Check whether `world_id` matches any entry in `filter` (empty filter matches all worlds).
pub fn matches_world_filter(world_id: &str, filter: &[String]) -> bool {
    if filter.is_empty() {
        return true;
    }
    let short = short_world_name(world_id);
    filter.iter().any(|w| {
        w.eq_ignore_ascii_case(world_id) || w.eq_ignore_ascii_case(short)
    })
}

/// Select the active animated header/footer frame for `world_id` at `tick`.
pub fn select_header_footer_frame<'a>(
    cfg: &'a HeaderFooterConfig,
    world_id: &str,
    tick: u64,
) -> Option<&'a HeaderFooterFrame> {
    let short = short_world_name(world_id);
    let frames = cfg
        .per_world
        .get(world_id)
        .or_else(|| cfg.per_world.get(short))
        .filter(|v| !v.is_empty())
        .unwrap_or(&cfg.frames);
    if frames.is_empty() {
        return None;
    }
    let total: u64 = frames
        .iter()
        .map(|f| u64::from(f.duration_ticks.max(1)))
        .sum();
    if total == 0 {
        return frames.first();
    }
    let mut pos = tick % total;
    for frame in frames {
        let dur = u64::from(frame.duration_ticks.max(1));
        if pos < dur {
            return Some(frame);
        }
        pos -= dur;
    }
    frames.last()
}

/// Resolved nametag & tablist sorting metadata for a player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedNametag {
    /// Deterministic `<= 16`-char team name sorted by group rank.
    pub team_name: String,
    pub prefix: String,
    pub suffix: String,
    pub tab_name: Option<String>,
    pub color: Option<char>,
    pub visibility: NametagVis,
}

/// Map a color name or single legacy hex char (`a`, `&c`, `gold`) to a MC legacy color char.
pub fn parse_color_char(raw: &str) -> Option<char> {
    let s = raw.trim().trim_start_matches(['&', '§']).to_ascii_lowercase();
    match s.as_str() {
        "0" | "black" => Some('0'),
        "1" | "dark_blue" | "dark-blue" => Some('1'),
        "2" | "dark_green" | "dark-green" => Some('2'),
        "3" | "dark_aqua" | "dark-aqua" => Some('3'),
        "4" | "dark_red" | "dark-red" => Some('4'),
        "5" | "dark_purple" | "dark-purple" => Some('5'),
        "6" | "gold" => Some('6'),
        "7" | "gray" | "grey" => Some('7'),
        "8" | "dark_gray" | "dark-gray" | "dark_grey" => Some('8'),
        "9" | "blue" => Some('9'),
        "a" | "green" => Some('a'),
        "b" | "aqua" => Some('b'),
        "c" | "red" => Some('c'),
        "d" | "light_purple" | "light-purple" => Some('d'),
        "e" | "yellow" => Some('e'),
        "f" | "white" => Some('f'),
        _ => None,
    }
}

/// Compute a deterministic `<= 16`-character scoreboard team name that sorts players in tab
/// by group priority (`sort_order` index first, then higher `weight` first, then group name).
pub fn compute_sort_team_name(cfg: &NametagsConfig, group: &str) -> String {
    let rank: u16 = if let Some(idx) = cfg
        .sort_order
        .iter()
        .position(|g| g.eq_ignore_ascii_case(group))
    {
        (idx as u16).min(999)
    } else if let Some(style) = cfg.groups.get(group) {
        let w = style.weight.unwrap_or(0).clamp(-4000, 4000);
        (5000 - w) as u16
    } else {
        9999
    };

    let clean_group: String = group
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .map(|c| c.to_ascii_lowercase())
        .take(8)
        .collect();
    let suffix = if clean_group.is_empty() {
        "def".to_string()
    } else {
        clean_group
    };
    format!("bt_{rank:04}_{suffix}")
}

/// Resolve nametag team, prefix, suffix, tab format, color, and visibility for a player.
pub fn resolve_nametag(
    cfg: &NametagsConfig,
    ctx: &PlaceholderContext,
    perm_prefix: Option<&str>,
    perm_suffix: Option<&str>,
) -> ResolvedNametag {
    let group_key = ctx.group.to_ascii_lowercase();
    let style = cfg
        .groups
        .get(&ctx.group)
        .or_else(|| cfg.groups.get(&group_key))
        .or_else(|| cfg.groups.get("default"));

    let raw_prefix = style
        .and_then(|s| s.prefix.as_deref())
        .filter(|p| !p.is_empty())
        .or(perm_prefix)
        .unwrap_or("");
    let raw_suffix = style
        .and_then(|s| s.suffix.as_deref())
        .filter(|p| !p.is_empty())
        .or(perm_suffix)
        .unwrap_or("");

    let prefix = expand_placeholders(raw_prefix, ctx);
    let suffix = expand_placeholders(raw_suffix, ctx);

    let tab_name = if let Some(fmt) = style.and_then(|s| s.tab_format.as_deref()) {
        Some(expand_placeholders(fmt, ctx))
    } else if !prefix.is_empty() || !suffix.is_empty() {
        Some(format!("{prefix}{}{suffix}", ctx.player))
    } else {
        None
    };

    let color = style
        .and_then(|s| s.color.as_deref())
        .and_then(parse_color_char);

    let hidden_in_world = !cfg.hide_nametags_in_worlds.is_empty()
        && matches_world_filter(&ctx.world, &cfg.hide_nametags_in_worlds);

    let visibility = if hidden_in_world {
        NametagVis::Never
    } else if let Some(vis) = style.and_then(|s| s.nametag_visibility.as_deref()) {
        NametagVis::parse(vis)
    } else {
        NametagVis::parse(&cfg.default_visibility)
    };

    let team_name = compute_sort_team_name(cfg, &ctx.group);

    ResolvedNametag {
        team_name,
        prefix,
        suffix,
        tab_name,
        color,
        visibility,
    }
}

/// Select the highest-priority matching scoreboard definition for a player.
pub fn select_scoreboard<'a, F>(
    cfg: &'a ScoreboardsConfig,
    world_id: &str,
    group: &str,
    has_perm: F,
) -> Option<(&'a str, &'a ScoreboardDef)>
where
    F: Fn(&str) -> bool,
{
    let mut best: Option<(&str, &ScoreboardDef)> = None;
    for (name, def) in &cfg.boards {
        if !matches_world_filter(world_id, &def.worlds) {
            continue;
        }
        if !def.groups.is_empty()
            && !def.groups.iter().any(|g| g.eq_ignore_ascii_case(group))
        {
            continue;
        }
        if let Some(perm) = def.permission.as_deref().filter(|p| !p.is_empty()) {
            if !has_perm(perm) {
                continue;
            }
        }
        match best {
            Some((_, cur)) if cur.priority >= def.priority => {}
            _ => best = Some((name.as_str(), def)),
        }
    }
    best
}

/// Split a sidebar line on `||` into `(left_text, optional_right_value)`.
pub fn split_sidebar_line(line: &str) -> (&str, Option<&str>) {
    if let Some((left, right)) = line.split_once("||") {
        (left.trim_end(), Some(right.trim_start()))
    } else {
        (line, None)
    }
}

/// Rendered sidebar state for diff comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedSidebar {
    pub board_name: String,
    pub title: String,
    pub rows: Vec<(String, Option<String>)>,
}

/// Render a scoreboard definition for `ctx`.
pub fn render_sidebar(
    board_name: &str,
    def: &ScoreboardDef,
    ctx: &PlaceholderContext,
) -> RenderedSidebar {
    let title = expand_placeholders(&def.title, ctx);
    let rows = def
        .lines
        .iter()
        .take(15)
        .map(|raw| {
            let expanded = expand_placeholders(raw, ctx);
            let (l, r) = split_sidebar_line(&expanded);
            (l.to_string(), r.map(str::to_string))
        })
        .collect();
    RenderedSidebar {
        board_name: board_name.to_string(),
        title,
        rows,
    }
}

/// Bossbar color enum (mirrors `bossbar::Color` without WIT dependency).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarColor {
    Pink,
    Blue,
    Red,
    Green,
    Yellow,
    Purple,
    White,
}

impl BarColor {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "pink" => Self::Pink,
            "blue" => Self::Blue,
            "red" => Self::Red,
            "green" => Self::Green,
            "purple" => Self::Purple,
            "white" => Self::White,
            _ => Self::Yellow,
        }
    }
}

/// Bossbar style enum (mirrors `bossbar::Style` without WIT dependency).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarStyle {
    Solid,
    Segmented6,
    Segmented10,
    Segmented12,
    Segmented20,
}

impl BarStyle {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "segmented-6" | "segmented_6" | "notched_6" | "6" => Self::Segmented6,
            "segmented-10" | "segmented_10" | "notched_10" | "10" => Self::Segmented10,
            "segmented-12" | "segmented_12" | "notched_12" | "12" => Self::Segmented12,
            "segmented-20" | "segmented_20" | "notched_20" | "20" => Self::Segmented20,
            _ => Self::Solid,
        }
    }
}

/// Evaluate a bossbar progress expression (`"tps"`, `"online"`, `"health"`, or float `0.0..=1.0`).
pub fn eval_bossbar_progress(expr: &str, ctx: &PlaceholderContext) -> f32 {
    let trimmed = expr.trim().to_ascii_lowercase();
    let val = match trimmed.as_str() {
        "tps" => (ctx.tps / 20.0) as f32,
        "online" => {
            if ctx.max_players > 0 {
                (ctx.online as f32) / (ctx.max_players as f32)
            } else {
                1.0
            }
        }
        "health" => {
            if ctx.max_health > 0.0 {
                ctx.health / ctx.max_health
            } else {
                1.0
            }
        }
        _ => trimmed.parse::<f32>().unwrap_or(1.0),
    };
    if val.is_finite() {
        val.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Rendered bossbar state for strict packet diffing.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderedBossbar {
    pub title: String,
    pub color: BarColor,
    pub style: BarStyle,
    /// Quantized to thousandths (`0..=1000`) to avoid float-noise packet churn.
    pub progress_milli: u16,
}

impl RenderedBossbar {
    pub fn from_def(def: &BossbarDef, ctx: &PlaceholderContext, frame_index: usize) -> Self {
        let raw_text = if !def.frames.is_empty() {
            &def.frames[frame_index % def.frames.len()]
        } else {
            &def.text
        };
        let progress = eval_bossbar_progress(&def.progress, ctx);
        let progress_milli = (progress * 1000.0).round().clamp(0.0, 1000.0) as u16;
        Self {
            title: expand_placeholders(raw_text, ctx),
            color: BarColor::parse(&def.color),
            style: BarStyle::parse(&def.style),
            progress_milli,
        }
    }

    pub fn progress_f32(&self) -> f32 {
        f32::from(self.progress_milli) / 1000.0
    }
}

/// Minimal bossbar mutation set computed by diffing previous vs desired bars.
#[derive(Debug, Default, PartialEq)]
pub struct BossbarDiff {
    pub to_show: Vec<(String, RenderedBossbar)>,
    pub to_update: Vec<(String, Option<String>, Option<f32>)>,
    pub to_hide: Vec<String>,
}

impl BossbarDiff {
    pub fn is_empty(&self) -> bool {
        self.to_show.is_empty() && self.to_update.is_empty() && self.to_hide.is_empty()
    }
}

/// Per-player diff cache ensuring unchanged frames transmit ZERO packets.
#[derive(Debug, Default, Clone)]
pub struct PlayerDiffState {
    pub last_header_footer: Option<(String, String)>,
    pub last_tablist_name: Option<Option<String>>,
    pub last_team: Option<String>,
    pub last_sidebar: Option<RenderedSidebar>,
    pub last_bossbars: BTreeMap<String, RenderedBossbar>,
}

impl PlayerDiffState {
    /// Returns `true` only if `(header, footer)` changed since last send.
    pub fn diff_header_footer(&mut self, header: String, footer: String) -> bool {
        let next = (header, footer);
        if self.last_header_footer.as_ref() == Some(&next) {
            false
        } else {
            self.last_header_footer = Some(next);
            true
        }
    }

    /// Returns `true` only if tablist display name changed.
    pub fn diff_tablist_name(&mut self, name: Option<String>) -> bool {
        if self.last_tablist_name.as_ref() == Some(&name) {
            false
        } else {
            self.last_tablist_name = Some(name);
            true
        }
    }

    /// Returns `Some(old_team)` if the player's team changed, or `None` if unchanged.
    /// When unchanged, returns `Err(())`.
    pub fn diff_team(&mut self, next_team: &str) -> Result<Option<String>, ()> {
        if self.last_team.as_deref() == Some(next_team) {
            return Err(());
        }
        let prev = self.last_team.replace(next_team.to_string());
        Ok(prev)
    }

    /// Returns `true` only if the sidebar content changed.
    pub fn diff_sidebar(&mut self, next: RenderedSidebar) -> bool {
        if self.last_sidebar.as_ref() == Some(&next) {
            false
        } else {
            self.last_sidebar = Some(next);
            true
        }
    }

    /// Clear cached sidebar (returns `true` if a sidebar was previously shown).
    pub fn clear_sidebar(&mut self) -> bool {
        self.last_sidebar.take().is_some()
    }

    /// Compute minimal bossbar diff `(to_show, to_update, to_hide)` and update cache.
    pub fn diff_bossbars(&mut self, desired: BTreeMap<String, RenderedBossbar>) -> BossbarDiff {
        let mut diff = BossbarDiff::default();

        for id in self.last_bossbars.keys() {
            if !desired.contains_key(id) {
                diff.to_hide.push(id.clone());
            }
        }

        for (id, next) in &desired {
            match self.last_bossbars.get(id) {
                None => {
                    diff.to_show.push((id.clone(), next.clone()));
                }
                Some(prev) => {
                    if prev.color != next.color || prev.style != next.style {
                        diff.to_hide.push(id.clone());
                        diff.to_show.push((id.clone(), next.clone()));
                    } else {
                        let title_changed = prev.title != next.title;
                        let prog_changed = prev.progress_milli != next.progress_milli;
                        if title_changed || prog_changed {
                            diff.to_update.push((
                                id.clone(),
                                title_changed.then(|| next.title.clone()),
                                prog_changed.then(|| next.progress_f32()),
                            ));
                        }
                    }
                }
            }
        }

        self.last_bossbars = desired;
        diff
    }
}

/// Persisted per-player toggle preferences (`plugins/tab/toggles.yml`).
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct ToggleStore {
    pub scoreboard_overrides: BTreeMap<String, bool>,
    pub bossbar_overrides: BTreeMap<String, bool>,
}

impl ToggleStore {
    pub fn from_yaml(raw: &str) -> Self {
        serde_yaml::from_str(raw).unwrap_or_default()
    }

    pub fn to_yaml(&self) -> String {
        serde_yaml::to_string(self).unwrap_or_default()
    }

    pub fn scoreboard_enabled(&self, uuid: &str, default_enabled: bool) -> bool {
        self.scoreboard_overrides
            .get(uuid)
            .copied()
            .unwrap_or(default_enabled)
    }

    pub fn bossbar_enabled(&self, uuid: &str, default_enabled: bool) -> bool {
        self.bossbar_overrides
            .get(uuid)
            .copied()
            .unwrap_or(default_enabled)
    }

    pub fn toggle_scoreboard(&mut self, uuid: &str, default_enabled: bool) -> bool {
        let next = !self.scoreboard_enabled(uuid, default_enabled);
        self.scoreboard_overrides.insert(uuid.to_string(), next);
        next
    }

    pub fn set_scoreboard(&mut self, uuid: &str, enabled: bool) {
        self.scoreboard_overrides.insert(uuid.to_string(), enabled);
    }

    pub fn toggle_bossbar(&mut self, uuid: &str, default_enabled: bool) -> bool {
        let next = !self.bossbar_enabled(uuid, default_enabled);
        self.bossbar_overrides.insert(uuid.to_string(), next);
        next
    }

    pub fn set_bossbar(&mut self, uuid: &str, enabled: bool) {
        self.bossbar_overrides.insert(uuid.to_string(), enabled);
    }
}

/// Cache of already-created scoreboard teams so team upserts/visibility calls are diffed globally.
#[derive(Debug, Default, Clone)]
pub struct TeamRegistry {
    pub teams: BTreeMap<String, (String, Option<char>, NametagVis)>,
    pub members: BTreeMap<String, BTreeSet<String>>,
}

impl TeamRegistry {
    /// Returns `(needs_upsert, needs_visibility_update)` for a team definition.
    pub fn diff_team_def(
        &mut self,
        team: &str,
        prefix: &str,
        color: Option<char>,
        vis: NametagVis,
    ) -> (bool, bool) {
        let next = (prefix.to_string(), color, vis);
        match self.teams.get(team) {
            Some(prev) => {
                let upsert = prev.0 != next.0 || prev.1 != next.1;
                let vis_changed = prev.2 != next.2 || upsert;
                if upsert || vis_changed {
                    self.teams.insert(team.to_string(), next);
                }
                (upsert, vis_changed)
            }
            None => {
                self.teams.insert(team.to_string(), next);
                (true, true)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_parses_cleanly() {
        let cfg = TabConfig::from_yaml(DEFAULT_CONFIG).expect("default yaml must parse");
        assert!(cfg.header_footer.enabled);
        assert_eq!(cfg.header_footer.frames.len(), 2);
        assert!(cfg.nametags.enabled);
        assert!(cfg.scoreboards.enabled);
        assert!(cfg.scoreboards.boards.contains_key("default"));
        assert!(!cfg.bossbars.enabled);
        assert_eq!(cfg.tick_interval(), 20);
    }

    #[test]
    fn placeholder_expansion_covers_all_fields_and_fast_path() {
        let ctx = PlaceholderContext {
            player: "Alex".to_string(),
            world: "minecraft:the_nether".to_string(),
            online: 12,
            max_players: 100,
            tps: 19.87,
            ping: 42,
            group: "admin".to_string(),
            prefix: "[Admin] ".to_string(),
            suffix: " *".to_string(),
            x: -15,
            y: 70,
            z: 204,
            health: 18.5,
            max_health: 20.0,
        };
        assert_eq!(expand_placeholders("plain text", &ctx), "plain text");
        assert_eq!(
            expand_placeholders(
                "%prefix%%player%%suffix% @ %world% (%x%,%y%,%z%) %online%/%max_players% tps=%tps% ping=%ping% grp=%group%",
                &ctx
            ),
            "[Admin] Alex * @ the_nether (-15,70,204) 12/100 tps=19.9 ping=42 grp=admin"
        );
        // Unknown placeholders stay untouched
        assert_eq!(expand_placeholders("keep %unknown% ok", &ctx), "keep %unknown% ok");
    }

    #[test]
    fn animation_frame_rotation_wraps_deterministically() {
        let cfg = TabConfig::builtin_default().header_footer;
        let f0 = select_header_footer_frame(&cfg, "minecraft:overworld", 0).unwrap();
        let f1 = select_header_footer_frame(&cfg, "minecraft:overworld", 60).unwrap();
        let f2 = select_header_footer_frame(&cfg, "minecraft:overworld", 120).unwrap();
        assert_ne!(f0.footer, f1.footer);
        assert_eq!(f0.footer, f2.footer);
    }

    #[test]
    fn group_sort_team_names_order_by_sort_order_and_fit_16_chars() {
        let cfg = TabConfig::builtin_default().nametags;
        let owner = compute_sort_team_name(&cfg, "owner");
        let admin = compute_sort_team_name(&cfg, "admin");
        let default = compute_sort_team_name(&cfg, "default");
        let unknown = compute_sort_team_name(&cfg, "very_long_custom_group_name");

        assert!(owner < admin);
        assert!(admin < default);
        assert!(default < unknown);
        assert!(owner.len() <= 16);
        assert!(unknown.len() <= 16);
    }

    #[test]
    fn nametag_visibility_respects_world_hide_list() {
        let mut cfg = TabConfig::builtin_default().nametags;
        cfg.hide_nametags_in_worlds = vec!["arena".to_string()];
        let ctx = PlaceholderContext {
            player: "Steve".to_string(),
            world: "minecraft:arena".to_string(),
            group: "admin".to_string(),
            ..Default::default()
        };
        let resolved = resolve_nametag(&cfg, &ctx, None, None);
        assert_eq!(resolved.visibility, NametagVis::Never);
        assert_eq!(resolved.color, Some('c'));
    }

    #[test]
    fn scoreboard_selection_respects_priority_world_group_and_permission() {
        let mut cfg = ScoreboardsConfig::default();
        cfg.boards.insert(
            "default".to_string(),
            ScoreboardDef {
                priority: 0,
                title: "Default".to_string(),
                ..Default::default()
            },
        );
        cfg.boards.insert(
            "nether_vip".to_string(),
            ScoreboardDef {
                priority: 10,
                title: "Nether VIP".to_string(),
                worlds: vec!["the_nether".to_string()],
                groups: vec!["vip".to_string()],
                permission: Some("board.vip".to_string()),
                ..Default::default()
            },
        );

        let (name, _) = select_scoreboard(&cfg, "minecraft:the_nether", "vip", |p| p == "board.vip").unwrap();
        assert_eq!(name, "nether_vip");

        let (name2, _) = select_scoreboard(&cfg, "minecraft:the_nether", "vip", |_| false).unwrap();
        assert_eq!(name2, "default");
    }

    #[test]
    fn sidebar_line_splitting_and_bossbar_progress() {
        assert_eq!(split_sidebar_line("TPS: || 20.0"), ("TPS:", Some("20.0")));
        assert_eq!(split_sidebar_line("Plain line"), ("Plain line", None));

        let ctx = PlaceholderContext {
            tps: 15.0,
            online: 25,
            max_players: 100,
            health: 10.0,
            max_health: 20.0,
            ..Default::default()
        };
        assert!((eval_bossbar_progress("tps", &ctx) - 0.75).abs() < 1e-4);
        assert!((eval_bossbar_progress("online", &ctx) - 0.25).abs() < 1e-4);
        assert!((eval_bossbar_progress("health", &ctx) - 0.5).abs() < 1e-4);
        assert!((eval_bossbar_progress("0.42", &ctx) - 0.42).abs() < 1e-4);
        assert!((eval_bossbar_progress("99.0", &ctx) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn packet_diff_state_emits_zero_packets_on_unchanged_frames() {
        let mut diff = PlayerDiffState::default();
        assert!(diff.diff_header_footer("H1".into(), "F1".into()));
        assert!(!diff.diff_header_footer("H1".into(), "F1".into()));
        assert!(diff.diff_header_footer("H2".into(), "F1".into()));

        let sb = RenderedSidebar {
            board_name: "default".into(),
            title: "T".into(),
            rows: vec![("A".into(), Some("1".into()))],
        };
        assert!(diff.diff_sidebar(sb.clone()));
        assert!(!diff.diff_sidebar(sb));

        let mut bars = BTreeMap::new();
        bars.insert(
            "welcome".to_string(),
            RenderedBossbar {
                title: "Hi".into(),
                color: BarColor::Yellow,
                style: BarStyle::Solid,
                progress_milli: 1000,
            },
        );
        let d1 = diff.diff_bossbars(bars.clone());
        assert_eq!(d1.to_show.len(), 1);
        assert!(d1.to_update.is_empty());
        assert!(d1.to_hide.is_empty());

        let d2 = diff.diff_bossbars(bars.clone());
        assert!(d2.is_empty());

        bars.get_mut("welcome").unwrap().progress_milli = 500;
        let d3 = diff.diff_bossbars(bars);
        assert!(d3.to_show.is_empty());
        assert_eq!(d3.to_update.len(), 1);
        assert_eq!(d3.to_update[0].1, None);
        assert_eq!(d3.to_update[0].2, Some(0.5));
    }

    #[test]
    fn toggle_store_round_trips_yaml() {
        let mut store = ToggleStore::default();
        assert!(store.scoreboard_enabled("u1", true));
        assert!(!store.toggle_scoreboard("u1", true));
        assert!(!store.scoreboard_enabled("u1", true));
        store.set_bossbar("u1", false);

        let yaml = store.to_yaml();
        let loaded = ToggleStore::from_yaml(&yaml);
        assert!(!loaded.scoreboard_enabled("u1", true));
        assert!(!loaded.bossbar_enabled("u1", true));
    }
}
