use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::mpsc;
use crate::world::TileType;

#[derive(Default, Clone, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BotStatus {
    #[default]
    Connecting,
    Connected,
    InGame,
    /// Blocked by 2FA (Advanced Account Protection). Retrying after 120 s.
    TwoFactorAuth,
    /// Server overloaded. Retrying after 30 s.
    ServerOverloaded,
    /// Too many logins at once. Retrying after 5 s.
    TooManyLogins,
    /// Client is outdated — server requires an update. Bot stopped.
    UpdateRequired,
    /// Server is under maintenance. Retrying after 600 s.
    Maintenance,
    /// Saved bot restored at startup that waits for a manual Reconnect (no network activity yet).
    Stopped,
}

impl fmt::Display for BotStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BotStatus::Connecting    => write!(f, "connecting"),
            BotStatus::Connected     => write!(f, "connected"),
            BotStatus::InGame        => write!(f, "in_game"),
            BotStatus::TwoFactorAuth    => write!(f, "two_factor_auth"),
            BotStatus::ServerOverloaded => write!(f, "server_overloaded"),
            BotStatus::TooManyLogins    => write!(f, "too_many_logins"),
            BotStatus::UpdateRequired   => write!(f, "update_required"),
            BotStatus::Maintenance      => write!(f, "maintenance"),
            BotStatus::Stopped          => write!(f, "stopped"),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct TileInfo {
    pub fg_item_id: u16,
    pub bg_item_id: u16,
    pub flags:      u16,
    pub tile_type:  TileType,
}

impl Default for TileInfo {
    fn default() -> Self {
        Self { fg_item_id: 0, bg_item_id: 0, flags: 0, tile_type: TileType::Basic }
    }
}

#[derive(Clone, Serialize)]
pub struct PlayerInfo {
    pub net_id:  u32,
    pub name:    String,
    pub pos_x:   f32,
    pub pos_y:   f32,
    pub country: String,
}

#[derive(Clone, Serialize)]
pub struct InvSlot {
    pub item_id:     u16,
    pub amount:      u8,
    pub is_active:   bool,
    pub action_type: u8,
}

#[derive(Clone, Serialize)]
pub struct WorldObjectInfo {
    pub uid:     u32,
    pub item_id: u16,
    pub x:       f32,
    pub y:       f32,
    pub count:   u8,
}

#[derive(Default, Clone, Serialize)]
pub struct TrackInfo {
    pub level:           u32,
    pub grow_id:         u64,
    pub install_date:    u64,
    pub global_playtime: u64,
    pub awesomeness:     u32,
}

#[derive(Default, Clone, Debug, Serialize)]
pub struct ProfileEffect {
    pub name:    String,
    pub item_id: u32,
}

/// What the game shows when the bot wrenches itself (level, active effects, account texts).
#[derive(Default, Clone, Debug, Serialize)]
pub struct ProfileInfo {
    pub name:       String,
    pub level:      u32,
    pub xp:         u64,
    pub xp_next:    u64,
    pub effects:    Vec<ProfileEffect>,
    /// Plain info lines (backpack slots, current world, total time played, ...).
    pub lines:      Vec<String>,
    /// Unix seconds when the dialog was received.
    pub updated_at: u64,
}

fn strip_colors(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '`' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// Parses the wrench dialog of the bot itself. Returns None when `text` is not that dialog
/// (another player's profile, a different dialog, or a different netID).
pub fn parse_profile_dialog(text: &str, own_net_id: u32) -> Option<ProfileInfo> {
    if !text.contains("add_popup_name|WrenchMenu") {
        return None;
    }
    let mut net_ok = false;
    let mut profile = ProfileInfo::default();
    let mut in_effects = false;
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        let parts: Vec<&str> = line.split('|').collect();
        match parts.first().copied().unwrap_or("") {
            "embed_data" if parts.get(1) == Some(&"netID") => {
                if parts.get(2).and_then(|v| v.parse::<u32>().ok()) == Some(own_net_id) {
                    net_ok = true;
                }
            }
            "add_player_info" => {
                profile.name = strip_colors(parts.get(1).copied().unwrap_or(""));
                profile.level = parts.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                profile.xp = parts.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
                profile.xp_next = parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "add_textbox" => {
                let t = strip_colors(parts.get(1).copied().unwrap_or("")).trim().to_string();
                if t.starts_with("Active effects") {
                    in_effects = true;
                } else {
                    in_effects = false;
                    if !t.is_empty() {
                        profile.lines.push(t);
                    }
                }
            }
            "add_smalltext" => {
                let t = strip_colors(parts.get(1).copied().unwrap_or("")).trim().to_string();
                if !t.is_empty() {
                    profile.lines.push(t);
                }
            }
            "add_label_with_icon" if in_effects => {
                let name = strip_colors(parts.get(2).copied().unwrap_or("")).trim().to_string();
                if !name.is_empty() {
                    profile.effects.push(ProfileEffect {
                        name,
                        item_id: parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(0),
                    });
                }
            }
            _ => {}
        }
    }
    if !net_ok {
        return None;
    }
    Some(profile)
}

#[derive(Clone, Serialize, Deserialize)]
pub struct BotDelays {
    pub place_ms:             u64,
    pub walk_ms:              u64,
    pub twofa_secs:           u64,
    pub server_overload_secs: u64,
    pub too_many_logins_secs: u64,
    pub maintenance_secs:     u64,
}

impl Default for BotDelays {
    fn default() -> Self {
        Self {
            place_ms:             500,
            walk_ms:              500,
            twofa_secs:           600,
            server_overload_secs: 30,
            too_many_logins_secs: 5,
            maintenance_secs:     600,
        }
    }
}

#[derive(Clone, Serialize)]
pub struct BotState {
    pub status:          BotStatus,
    pub username:        String,
    pub mac:             String,
    pub world_name:      String,
    /// Tile-coordinate position (pixels ÷ 32).
    pub pos_x:           f32,
    pub pos_y:           f32,
    pub world_width:     u32,
    pub world_height:    u32,
    pub tiles:           Vec<TileInfo>,
    pub objects:         Vec<WorldObjectInfo>,
    pub players:         Vec<PlayerInfo>,
    pub inventory:       Vec<InvSlot>,
    /// Maximum number of inventory slots the bot has (from SendInventoryState).
    pub inventory_size:  u32,
    pub gems:            i32,
    pub console:         Vec<String>,
    /// Round-trip time in milliseconds from ENet, updated every run loop tick.
    pub ping_ms: u32,
    /// Configurable delays for bot actions.
    pub delays: BotDelays,
    pub track_info: Option<TrackInfo>,
    /// Result of the last wrench on the bot itself (active effects etc.).
    pub profile: Option<ProfileInfo>,
    /// Whether the run loop should auto-collect nearby dropped items.
    pub auto_collect: bool,
    /// Auto-collect half-extent in tiles (1–5): axis-aligned square |Δx|,|Δy| ≤ tiles×32 px.
    pub collect_radius_tiles: u8,
    /// Item IDs to skip when auto-collecting (sorted, unique in API responses).
    pub collect_blacklist: Vec<u16>,
    /// Skip gems (item ID 112) during auto-collect when true.
    pub ignore_gems: bool,
    /// Script text saved with the bot from the dashboard (restored after a restart).
    pub script: String,
    /// Skip essences (item IDs 5024/5026/5028/5030) during auto-collect when true.
    pub ignore_essences: bool,
    /// Leave world automatically when a mod is detected via OnSpawn.
    pub auto_leave_on_mod: bool,
    /// Send `/ban <name>` when any non-local player spawns.
    pub auto_ban: bool,
    /// Skip objects with no reachable A* path during auto-collect.
    pub collect_path_check: bool,
    /// Whether the bot should automatically reconnect after a disconnect.
    pub auto_reconnect: bool,
}

impl Default for BotState {
    fn default() -> Self {
        Self {
            status: BotStatus::default(),
            username: String::new(),
            mac: String::new(),
            world_name: String::new(),
            pos_x: 0.0,
            pos_y: 0.0,
            world_width: 0,
            world_height: 0,
            tiles: Vec::new(),
            objects: Vec::new(),
            players: Vec::new(),
            inventory: Vec::new(),
            inventory_size: 0,
            gems: 0,
            console: Vec::new(),
            ping_ms: 0,
            delays: BotDelays::default(),
            track_info: None,
            profile: None,
            auto_collect: true,
            collect_radius_tiles: 3,
            collect_blacklist: Vec::new(),
            ignore_gems: false,
            script: String::new(),
            ignore_essences: false,
            auto_leave_on_mod: false,
            auto_ban: false,
            collect_path_check: true,
            auto_reconnect: true,
        }
    }
}

pub enum BotCommand {
    Move { x: i32, y: i32 },
    WalkTo { x: u32, y: u32 },
    RunScript { content: String },
    StopScript,
    Say { text: String },
    Warp { name: String, id: String },
    Disconnect,
    Reconnect,
    Place { x: i32, y: i32, item: u32 },
    Hit { x: i32, y: i32 },
    Wrench { x: i32, y: i32 },
    Wear { item_id: u32 },
    Unwear { item_id: u32 },
    Drop { item_id: u32, count: u32 },
    Trash { item_id: u32, count: u32 },
    LeaveWorld,
    Respawn,
    FindPath { x: u32, y: u32 },
    SetDelays(BotDelays),
    SetAutoCollect { enabled: bool },
    SetCollectConfig {
        radius_tiles: u8,
        blacklist: Vec<u16>,
    },
    SetAutoReconnect { enabled: bool },
    SaveScript { content: String },
    AcceptAccess,
    /// Wrench the bot itself to refresh `BotState::profile`.
    RefreshProfile,
}

pub type CmdSender   = mpsc::Sender<BotCommand>;
pub type CmdReceiver = mpsc::Receiver<BotCommand>;
