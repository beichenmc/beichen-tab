#![forbid(unsafe_code)]
//! `tab` — Independent Rust/WASM tablist, nametag, sidebar scoreboard, and bossbar plugin
//! for BeichenMC.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use beichen_plugin_bindings::Guest;
use beichen_plugin_bindings::bindings;
use beichen_plugin_bindings::bindings::beichenmc::plugin::bossbar::{
    self, Color as WitBarColor, Style as WitBarStyle,
};
use beichen_plugin_bindings::bindings::beichenmc::plugin::commands::{CommandSender, SenderKind};
use beichen_plugin_bindings::bindings::beichenmc::plugin::events::{self, Event, EventKind};
use beichen_plugin_bindings::bindings::beichenmc::plugin::scoreboard::{
    self, SidebarValueLine, SidebarValueSpec,
};
use beichen_plugin_bindings::bindings::beichenmc::plugin::types::{
    ChatTarget, Priority, TabListSpec, TeamMember, TeamOp, TeamUpsert,
};
use beichen_plugin_bindings::bindings::beichenmc::plugin::{
    log, player, scheduler, server, storage,
};
use beichen_plugin_bindings::bindings::team_nametag::{NametagVisibility, set_nametag_visibility};
use parking_lot::Mutex;
use tab_core::{
    BarColor, BarStyle, DEFAULT_CONFIG, NametagVis, PlaceholderContext, PlayerDiffState,
    RenderedBossbar, TabConfig, TeamRegistry, ToggleStore, expand_placeholders,
    matches_world_filter, render_sidebar, resolve_nametag, select_header_footer_frame,
    select_scoreboard,
};

const CONFIG_FILE: &str = "config.yml";
const TOGGLES_FILE: &str = "toggles.yml";
const SIDEBAR_OBJECTIVE: &str = "beichen_tab_sb";
const PREFIX: &str = "<gold>[Tab]</gold> <gray>";

struct Runtime {
    config: TabConfig,
    toggles: ToggleStore,
    diffs: HashMap<String, PlayerDiffState>,
    teams: TeamRegistry,
    timer_task: Option<u32>,
    tick_counter: u64,
    frame_counter: usize,
}

impl Runtime {
    fn new() -> Self {
        Self {
            config: TabConfig::builtin_default(),
            toggles: ToggleStore::default(),
            diffs: HashMap::new(),
            teams: TeamRegistry::default(),
            timer_task: None,
            tick_counter: 0,
            frame_counter: 0,
        }
    }

    fn load_config(&mut self) {
        match storage::read_config(CONFIG_FILE) {
            Some(raw) => match TabConfig::from_yaml(&raw) {
                Ok(cfg) => self.config = cfg,
                Err(err) => {
                    log::log(
                        log::Level::Warn,
                        &format!("failed to parse {CONFIG_FILE}: {err}; using defaults"),
                    );
                    self.config = TabConfig::builtin_default();
                }
            },
            None => {
                let _ = storage::write_file(CONFIG_FILE, DEFAULT_CONFIG.as_bytes());
                self.config = TabConfig::builtin_default();
            }
        }
    }

    fn load_toggles(&mut self) {
        if let Some(bytes) = storage::read_file(TOGGLES_FILE) {
            if let Ok(text) = String::from_utf8(bytes) {
                self.toggles = ToggleStore::from_yaml(&text);
            }
        }
    }

    fn save_toggles(&self) {
        let yaml = self.toggles.to_yaml();
        let _ = storage::write_file(TOGGLES_FILE, yaml.as_bytes());
    }

    fn ensure_timer(&mut self) {
        if self.timer_task.is_none() {
            let iv = self.config.tick_interval();
            let id = scheduler::run_task_timer(iv, iv);
            self.timer_task = Some(id);
        }
    }

    fn stop_timer(&mut self) {
        if let Some(id) = self.timer_task.take() {
            scheduler::cancel_task(id);
        }
    }

    fn restart_timer_if_running(&mut self) {
        if self.timer_task.is_some() {
            self.stop_timer();
            self.ensure_timer();
        }
    }

    fn clear_all_diffs(&mut self) {
        self.diffs.clear();
        self.teams = TeamRegistry::default();
    }
}

static STATE: LazyLock<Mutex<Runtime>> = LazyLock::new(|| Mutex::new(Runtime::new()));

fn format_text(input: &str) -> String {
    if input.contains('<') && input.contains('>') {
        beichen_plugin_fmt::minimessage_to_json(input)
    } else if input.contains('&') || input.contains('§') {
        beichen_plugin_fmt::legacy_to_json(input)
    } else {
        beichen_plugin_fmt::minimessage_to_json(input)
    }
}

fn send_mm(target: &ChatTarget, mm: &str) {
    server::send_chat(target, &beichen_plugin_fmt::minimessage_to_json(mm));
}

fn to_wit_color(c: BarColor) -> WitBarColor {
    match c {
        BarColor::Pink => WitBarColor::Pink,
        BarColor::Blue => WitBarColor::Blue,
        BarColor::Red => WitBarColor::Red,
        BarColor::Green => WitBarColor::Green,
        BarColor::Yellow => WitBarColor::Yellow,
        BarColor::Purple => WitBarColor::Purple,
        BarColor::White => WitBarColor::White,
    }
}

fn to_wit_style(s: BarStyle) -> WitBarStyle {
    match s {
        BarStyle::Solid => WitBarStyle::Solid,
        BarStyle::Segmented6 => WitBarStyle::Segmented6,
        BarStyle::Segmented10 => WitBarStyle::Segmented10,
        BarStyle::Segmented12 => WitBarStyle::Segmented12,
        BarStyle::Segmented20 => WitBarStyle::Segmented20,
    }
}

fn named_color(c: Option<char>) -> String {
    match c {
        Some('0') => "black",
        Some('1') => "dark_blue",
        Some('2') => "dark_green",
        Some('3') => "dark_aqua",
        Some('4') => "dark_red",
        Some('5') => "dark_purple",
        Some('6') => "gold",
        Some('7') => "gray",
        Some('8') => "dark_gray",
        Some('9') => "blue",
        Some('a') => "green",
        Some('b') => "aqua",
        Some('c') => "red",
        Some('d') => "light_purple",
        Some('e') => "yellow",
        Some('f') => "white",
        _ => "white",
    }
    .to_string()
}

fn to_wit_vis(v: NametagVis) -> NametagVisibility {
    match v {
        NametagVis::Always => NametagVisibility::Always,
        NametagVis::Never => NametagVisibility::Never,
        NametagVis::ForOtherTeams => NametagVisibility::ForOtherTeams,
    }
}

fn sender_target(sender: &CommandSender) -> ChatTarget {
    match sender.kind {
        SenderKind::Console => ChatTarget::Console,
        SenderKind::Player => sender
            .player
            .clone()
            .map(ChatTarget::Player)
            .unwrap_or(ChatTarget::Console),
    }
}

fn sender_has_perm(sender: &CommandSender, node: &str) -> bool {
    match sender.kind {
        SenderKind::Console => true,
        SenderKind::Player => sender
            .player
            .as_deref()
            .is_some_and(|uid| player::has_permission(uid, node)),
    }
}

/// Refresh all online players using one batched snapshot of online player metadata.
fn refresh_all(rt: &mut Runtime) {
    let infos = server::online_players();
    if infos.is_empty() {
        rt.stop_timer();
        return;
    }
    let online_count = infos.len();
    let max_players = server::get_max_players();
    let tps = server::tps();

    // Fetch health snapshot once per refresh cycle only if bossbars or health placeholders are active.
    let health_map: HashMap<String, (f32, f32)> = if rt.config.bossbars.enabled {
        player::online_players()
            .into_iter()
            .map(|s| (s.player, (s.health, s.max_health)))
            .collect()
    } else {
        HashMap::new()
    };

    let mut team_ops: Vec<TeamOp> = Vec::new();
    let mut vis_updates: Vec<(String, NametagVisibility)> = Vec::new();

    for info in &infos {
        let uid = &info.uuid;
        let group = player::primary_group(uid).unwrap_or_else(|| "default".to_string());
        let perm_prefix = scoreboard::rank_prefix(uid);
        let perm_suffix = scoreboard::rank_suffix(uid);
        let (health, max_health) = health_map.get(uid).copied().unwrap_or((20.0, 20.0));

        let ctx = PlaceholderContext {
            player: info.name.clone(),
            world: info.world.clone(),
            online: online_count,
            max_players,
            tps,
            ping: info.ping_ms as i32,
            group,
            prefix: perm_prefix.clone().unwrap_or_default(),
            suffix: perm_suffix.clone().unwrap_or_default(),
            x: info.x.floor() as i32,
            y: info.y.floor() as i32,
            z: info.z.floor() as i32,
            health,
            max_health,
        };

        let diff = rt.diffs.entry(uid.clone()).or_default();

        // 1. Header & Footer (diffed per viewer)
        if rt.config.header_footer.enabled {
            if let Some(frame) =
                select_header_footer_frame(&rt.config.header_footer, &ctx.world, rt.tick_counter)
            {
                let header_raw = frame
                    .header
                    .iter()
                    .map(|l| expand_placeholders(l, &ctx))
                    .collect::<Vec<_>>()
                    .join("\n");
                let footer_raw = frame
                    .footer
                    .iter()
                    .map(|l| expand_placeholders(l, &ctx))
                    .collect::<Vec<_>>()
                    .join("\n");
                if diff.diff_header_footer(header_raw.clone(), footer_raw.clone()) {
                    scoreboard::send_tab_list(
                        uid,
                        &TabListSpec {
                            header: format_text(&header_raw),
                            footer: format_text(&footer_raw),
                        },
                    );
                }
            }
        }

        // 2. Nametags & Group-Sorted Tablist
        if rt.config.nametags.enabled {
            let resolved = resolve_nametag(
                &rt.config.nametags,
                &ctx,
                perm_prefix.as_deref(),
                perm_suffix.as_deref(),
            );

            let (needs_upsert, needs_vis) = rt.teams.diff_team_def(
                &resolved.team_name,
                &resolved.prefix,
                resolved.color,
                resolved.visibility,
            );
            if needs_upsert {
                team_ops.push(TeamOp::Upsert(TeamUpsert {
                    name: resolved.team_name.clone(),
                    prefix: resolved.prefix.clone(),
                    color: named_color(resolved.color),
                    friendly_fire: true,
                }));
            }
            if needs_vis {
                vis_updates.push((resolved.team_name.clone(), to_wit_vis(resolved.visibility)));
            }

            if let Ok(prev_team) = diff.diff_team(&resolved.team_name) {
                if let Some(old) = prev_team {
                    team_ops.push(TeamOp::RemoveMember(TeamMember {
                        team: old,
                        entry: info.name.clone(),
                    }));
                }
                team_ops.push(TeamOp::AddMember(TeamMember {
                    team: resolved.team_name.clone(),
                    entry: info.name.clone(),
                }));
            }

            if diff.diff_tablist_name(resolved.tab_name.clone()) {
                let formatted = resolved.tab_name.as_deref().map(format_text);
                scoreboard::set_tablist_name(uid, formatted.as_deref());
            }
        }

        // 3. Per-player Sidebar Scoreboard (diffed per viewer)
        if rt.config.scoreboards.enabled
            && rt
                .toggles
                .scoreboard_enabled(uid, rt.config.scoreboards.default_enabled)
        {
            if let Some((board_name, def)) =
                select_scoreboard(&rt.config.scoreboards, &ctx.world, &ctx.group, |p| {
                    player::has_permission(uid, p)
                })
            {
                let rendered = render_sidebar(board_name, def, &ctx);
                if diff.diff_sidebar(rendered.clone()) {
                    let rows: Vec<Option<SidebarValueLine>> = rendered
                        .rows
                        .iter()
                        .map(|(left, right)| {
                            Some(SidebarValueLine {
                                text: format_text(left),
                                value: right.as_deref().map(format_text),
                            })
                        })
                        .collect();
                    scoreboard::set_player_sidebar_values(
                        uid,
                        &SidebarValueSpec {
                            objective: SIDEBAR_OBJECTIVE.to_string(),
                            title: format_text(&rendered.title),
                            rows,
                        },
                    );
                }
            } else if diff.clear_sidebar() {
                scoreboard::clear(uid, SIDEBAR_OBJECTIVE);
            }
        } else if diff.clear_sidebar() {
            scoreboard::clear(uid, SIDEBAR_OBJECTIVE);
        }

        // 4. Per-player Bossbars (strictly diffed)
        let mut desired_bars: BTreeMap<String, RenderedBossbar> = BTreeMap::new();
        if rt.config.bossbars.enabled
            && rt
                .toggles
                .bossbar_enabled(uid, rt.config.bossbars.default_enabled)
        {
            for (bar_id, def) in &rt.config.bossbars.bars {
                if !matches_world_filter(&ctx.world, &def.worlds) {
                    continue;
                }
                if let Some(perm) = def.permission.as_deref().filter(|p| !p.is_empty()) {
                    if !player::has_permission(uid, perm) {
                        continue;
                    }
                }
                let full_id = format!("bt:{bar_id}");
                desired_bars.insert(
                    full_id,
                    RenderedBossbar::from_def(def, &ctx, rt.frame_counter),
                );
            }
        }
        let bar_diff = diff.diff_bossbars(desired_bars);
        for id in bar_diff.to_hide {
            bossbar::hide(uid, &id);
        }
        for (id, bar) in bar_diff.to_show {
            bossbar::show(
                uid,
                &id,
                &format_text(&bar.title),
                to_wit_color(bar.color),
                to_wit_style(bar.style),
                bar.progress_f32(),
            );
        }
        for (id, title_opt, prog_opt) in bar_diff.to_update {
            let formatted_title = title_opt.as_deref().map(format_text);
            bossbar::update(uid, &id, formatted_title.as_deref(), prog_opt);
        }
    }

    if !team_ops.is_empty() {
        scoreboard::apply_team_ops(&team_ops);
    }
    for (team, vis) in vis_updates {
        set_nametag_visibility(&team, vis);
    }
}

fn handle_toggle_scoreboard(sender: &CommandSender, mode: Option<&str>) -> bool {
    let target = sender_target(sender);
    let Some(uid) = sender.player.as_deref() else {
        send_mm(&target, &format!("{PREFIX}<red>Players only.</red>"));
        return true;
    };
    if !sender_has_perm(sender, "tab.scoreboard.toggle") {
        send_mm(&target, &format!("{PREFIX}<red>No permission.</red>"));
        return true;
    }
    let mut rt = STATE.lock();
    let default_on = rt.config.scoreboards.default_enabled;
    let enabled = match mode.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("on" | "enable" | "true") => {
            rt.toggles.set_scoreboard(uid, true);
            true
        }
        Some("off" | "disable" | "false") => {
            rt.toggles.set_scoreboard(uid, false);
            false
        }
        _ => rt.toggles.toggle_scoreboard(uid, default_on),
    };
    rt.save_toggles();
    refresh_all(&mut rt);
    let label = if enabled {
        "<green>enabled</green>"
    } else {
        "<red>disabled</red>"
    };
    send_mm(&target, &format!("{PREFIX}Scoreboard {label}."));
    true
}

fn handle_toggle_bossbar(sender: &CommandSender, mode: Option<&str>) -> bool {
    let target = sender_target(sender);
    let Some(uid) = sender.player.as_deref() else {
        send_mm(&target, &format!("{PREFIX}<red>Players only.</red>"));
        return true;
    };
    if !sender_has_perm(sender, "tab.bossbar.toggle") {
        send_mm(&target, &format!("{PREFIX}<red>No permission.</red>"));
        return true;
    }
    let mut rt = STATE.lock();
    let default_on = rt.config.bossbars.default_enabled;
    let enabled = match mode.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("on" | "enable" | "true") => {
            rt.toggles.set_bossbar(uid, true);
            true
        }
        Some("off" | "disable" | "false") => {
            rt.toggles.set_bossbar(uid, false);
            false
        }
        _ => rt.toggles.toggle_bossbar(uid, default_on),
    };
    rt.save_toggles();
    refresh_all(&mut rt);
    let label = if enabled {
        "<green>enabled</green>"
    } else {
        "<red>disabled</red>"
    };
    send_mm(&target, &format!("{PREFIX}Bossbar {label}."));
    true
}

struct TabPlugin;

impl Guest for TabPlugin {
    fn on_enable() {
        events::register(EventKind::PlayerJoin, Priority::Monitor, false);
        events::register(EventKind::PlayerQuit, Priority::Monitor, false);
        events::register(EventKind::DimensionChange, Priority::Monitor, false);
        events::register(EventKind::GameModeChange, Priority::Monitor, false);

        let mut rt = STATE.lock();
        rt.load_config();
        rt.load_toggles();
        if !server::online_players().is_empty() {
            rt.ensure_timer();
            refresh_all(&mut rt);
        }
        log::log(log::Level::Info, "beichen-tab enabled");
    }

    fn on_disable() {
        let mut rt = STATE.lock();
        rt.stop_timer();
        for (uid, diff) in rt.diffs.drain() {
            if diff.last_sidebar.is_some() {
                scoreboard::clear(&uid, SIDEBAR_OBJECTIVE);
            }
            for bar_id in diff.last_bossbars.keys() {
                bossbar::hide(&uid, bar_id);
            }
        }
    }

    fn on_event(_handler_id: u32, event: Event) -> Event {
        match &event {
            Event::PlayerJoin(_) => {
                let mut rt = STATE.lock();
                rt.ensure_timer();
                refresh_all(&mut rt);
            }
            Event::PlayerQuit(ev) => {
                let mut rt = STATE.lock();
                if let Some(diff) = rt.diffs.remove(&ev.player) {
                    for bar_id in diff.last_bossbars.keys() {
                        bossbar::hide(&ev.player, bar_id);
                    }
                }
                if server::online_players().len() <= 1 {
                    rt.stop_timer();
                }
            }
            Event::DimensionChange(_) | Event::GameModeChange(_) => {
                let mut rt = STATE.lock();
                refresh_all(&mut rt);
            }
            _ => {}
        }
        event
    }

    fn on_command(sender: CommandSender, label: String, args: Vec<String>) -> bool {
        let cmd = label.to_ascii_lowercase();
        let target = sender_target(&sender);

        match cmd.as_str() {
            "sb" | "scoreboard" => {
                let sub = args.first().map(String::as_str);
                if cmd == "scoreboard"
                    && !matches!(
                        sub.map(|s| s.to_ascii_lowercase()).as_deref(),
                        None | Some("toggle" | "on" | "off" | "enable" | "disable")
                    )
                {
                    return false;
                }
                return handle_toggle_scoreboard(&sender, sub);
            }
            "bossbar" => {
                let sub = args.first().map(String::as_str);
                if !matches!(
                    sub.map(|s| s.to_ascii_lowercase()).as_deref(),
                    None | Some("toggle" | "on" | "off" | "enable" | "disable")
                ) {
                    return false;
                }
                return handle_toggle_bossbar(&sender, sub);
            }
            "tab" => {}
            _ => return false,
        }

        let sub = args
            .first()
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        match sub.as_str() {
            "reload" => {
                if !sender_has_perm(&sender, "tab.reload") && !sender_has_perm(&sender, "tab.admin")
                {
                    send_mm(&target, &format!("{PREFIX}<red>No permission.</red>"));
                    return true;
                }
                let mut rt = STATE.lock();
                rt.load_config();
                rt.clear_all_diffs();
                rt.restart_timer_if_running();
                refresh_all(&mut rt);
                send_mm(&target, &format!("{PREFIX}<green>Configuration reloaded.</green>"));
                true
            }
            "scoreboard" | "sb" => handle_toggle_scoreboard(&sender, args.get(1).map(String::as_str)),
            "bossbar" | "bb" => handle_toggle_bossbar(&sender, args.get(1).map(String::as_str)),
            "debug" => {
                if !sender_has_perm(&sender, "tab.debug") && !sender_has_perm(&sender, "tab.admin")
                {
                    send_mm(&target, &format!("{PREFIX}<red>No permission.</red>"));
                    return true;
                }
                let lookup = args
                    .get(1)
                    .cloned()
                    .or_else(|| sender.player.clone())
                    .unwrap_or_default();
                let Some(info) = server::get_player_info(&lookup) else {
                    send_mm(&target, &format!("{PREFIX}<red>Player not found.</red>"));
                    return true;
                };
                let rt = STATE.lock();
                let group =
                    player::primary_group(&info.uuid).unwrap_or_else(|| "default".to_string());
                let diff = rt.diffs.get(&info.uuid);
                let team = diff
                    .and_then(|d| d.last_team.as_deref())
                    .unwrap_or("<none>");
                let board = diff
                    .and_then(|d| d.last_sidebar.as_ref())
                    .map(|s| s.board_name.as_str())
                    .unwrap_or("<none>");
                let bars = diff.map(|d| d.last_bossbars.len()).unwrap_or(0);
                send_mm(
                    &target,
                    &format!(
                        "{PREFIX}Debug <white>{}</white>: group=<yellow>{group}</yellow>, team=<aqua>{team}</aqua>, board=<green>{board}</green>, bossbars=<gold>{bars}</gold>",
                        info.name
                    ),
                );
                true
            }
            _ => {
                send_mm(
                    &target,
                    &format!("{PREFIX}Usage: <white>/tab <reload|scoreboard|bossbar|debug></white>"),
                );
                true
            }
        }
    }

    fn on_tab_complete(_sender: CommandSender, label: String, args: Vec<String>) -> Vec<String> {
        let pfx = args
            .last()
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        match label.to_ascii_lowercase().as_str() {
            "tab" => {
                if args.len() <= 1 {
                    ["reload", "scoreboard", "bossbar", "debug"]
                        .into_iter()
                        .filter(|s| s.starts_with(&pfx))
                        .map(str::to_string)
                        .collect()
                } else if args.len() == 2 {
                    match args[0].to_ascii_lowercase().as_str() {
                        "scoreboard" | "bossbar" => ["toggle", "on", "off"]
                            .into_iter()
                            .filter(|s| s.starts_with(&pfx))
                            .map(str::to_string)
                            .collect(),
                        "debug" => server::online_players()
                            .into_iter()
                            .map(|p| p.name)
                            .filter(|n| n.to_ascii_lowercase().starts_with(&pfx))
                            .collect(),
                        _ => Vec::new(),
                    }
                } else {
                    Vec::new()
                }
            }
            "sb" | "scoreboard" | "bossbar" if args.len() <= 1 => ["toggle", "on", "off"]
                .into_iter()
                .filter(|s| s.starts_with(&pfx))
                .map(str::to_string)
                .collect(),
            _ => Vec::new(),
        }
    }

    fn on_task(task_id: u32) {
        let mut rt = STATE.lock();
        if rt.timer_task != Some(task_id) {
            return;
        }
        let iv = u64::from(rt.config.tick_interval());
        rt.tick_counter = rt.tick_counter.saturating_add(iv);
        rt.frame_counter = rt.frame_counter.wrapping_add(1);
        refresh_all(&mut rt);
    }
}

bindings::export!(TabPlugin with_types_in bindings);
