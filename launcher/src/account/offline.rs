//! Local player profiles for offline-mode play. These identities do not authenticate with
//! Microsoft/Mojang and cannot join online-mode servers.
use super::GameSession;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub uuid: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Profiles {
    profiles: Vec<Profile>,
    selected: Option<String>,
}

fn path() -> PathBuf {
    crate::backend::data_dir().join("offline-accounts.json")
}

fn load() -> Profiles {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save(profiles: &Profiles) -> Result<(), String> {
    let path = path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let data = serde_json::to_vec_pretty(profiles).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, data)
        .and_then(|_| std::fs::rename(&tmp, &path))
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })
}

/// Add a local profile. Minecraft Java names are 3–16 ASCII letters, digits or underscores.
pub fn add(name: &str) -> Result<Profile, String> {
    let name = name.trim();
    if !(3..=16).contains(&name.len())
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err("Player names must be 3–16 letters, digits or underscores.".into());
    }
    let mut data = load();
    if data.profiles.iter().any(|p| p.name.eq_ignore_ascii_case(name)) {
        return Err("An offline profile with that name already exists.".into());
    }
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let uuid = format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],bytes[1],bytes[2],bytes[3],bytes[4],bytes[5],bytes[6],bytes[7],
        bytes[8],bytes[9],bytes[10],bytes[11],bytes[12],bytes[13],bytes[14],bytes[15]
    );
    let profile = Profile { name: name.to_owned(), uuid };
    data.profiles.push(profile.clone());
    data.selected = Some(profile.uuid.clone());
    save(&data)?;
    Ok(profile)
}

/// Turn off the local profile and return game launches to the selected Microsoft account.
pub fn disable() -> Result<(), String> {
    let mut data = load();
    data.selected = None;
    save(&data)
}

/// List the local profiles.
pub fn list() -> Vec<Profile> {
    load().profiles
}

/// Select an existing local profile.
pub fn select(who: &str) -> Result<(), String> {
    let mut data = load();
    let profile = data.profiles.iter()
        .find(|p| p.name.eq_ignore_ascii_case(who) || p.uuid.eq_ignore_ascii_case(who))
        .ok_or("That offline profile was not found.")?;
    data.selected = Some(profile.uuid.clone());
    save(&data)
}

/// Remove a local profile.
pub fn remove(who: &str) -> Result<(), String> {
    let mut data = load();
    let found = data.profiles.iter()
        .find(|p| p.name.eq_ignore_ascii_case(who) || p.uuid.eq_ignore_ascii_case(who))
        .map(|p| p.uuid.clone())
        .ok_or("That offline profile was not found.")?;
    data.profiles.retain(|p| p.uuid != found);
    if data.selected.as_deref() == Some(found.as_str()) {
        data.selected = data.profiles.first().map(|p| p.uuid.clone());
    }
    save(&data)
}

/// Return the selected local profile, if any.
pub fn selected() -> Result<Option<Profile>, NoProfile> {
    let data = load();
    match data.selected {
        Some(uuid) => data.profiles.into_iter().find(|p| p.uuid == uuid)
            .map(Some).ok_or(NoProfile),
        None => Ok(None),
    }
}

#[derive(Debug)]
pub struct NoProfile;

impl std::fmt::Display for NoProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("The selected offline profile is missing. Select or add a local profile again.")
    }
}
impl std::error::Error for NoProfile {}

/// Write a one-use game session. This is a local identity, not an authenticated account.
pub fn write_game_session(game_home: &Path, profile: &Profile) -> Result<GameSession, String> {
    let dir = game_home.join("sessions");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Remove expired handoffs left by launches that never reached the game.
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let expired = entry.metadata().and_then(|m| m.modified())
                .is_ok_and(|modified| modified.elapsed().is_ok_and(|age| age > std::time::Duration::from_secs(120)));
            if expired {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
    let mut random = [0u8; 12];
    getrandom::fill(&mut random).map_err(|e| e.to_string())?;
    let suffix: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let file = dir.join(format!("offline-{suffix}.json"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(0o600);
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }
    let mut handle = options.open(&file).map_err(|e| e.to_string())?;
    let body = serde_json::json!({
        "name": profile.name,
        "uuid": profile.uuid.replace('-', ""),
        "access_token": "0",
        "user_type": "legacy",
        "xuid": null
    });
    use std::io::Write;
    handle.write_all(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
    Ok(GameSession {
        file: Some(file),
        offline: Some("Local offline profile: online-mode servers require a Microsoft-authenticated account.".into()),
        env: Vec::new(),
    })
}
