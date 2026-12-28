//! Android: an update of the app from inside it. The newest release is asked of GitHub at the
//! start; a card, drawn by the launcher or over the game's title, offers it; Update downloads its
//! APK here, checks it and hands it to Android's installer, which asks the player (and, the first
//! time, to allow installs from Doge Client). Later asks again in a day. Only a release asks: a
//! test build is signed with another key, and one with a sign-in of its own would lose it
//! (`STARLING_UPDATE_TEST=<version>` makes one ask as that version, to try the card).
use crate::starling_releases::{self as releases, Update as Release};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How long Later keeps the card away.
const LATER: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Clone, PartialEq)]
enum Stage {
    Ask,
    Downloading,
    /// The installer was shown; it may be shown again.
    Installing,
    Failed(String),
}

/// What the check and the download threads hand over.
#[derive(Default)]
struct Shared {
    /// A check asked for by the player is over: what to tell them when nothing is newer.
    said: Option<&'static str>,
    release: Option<Release>,
    done: u64,
    total: u64,
    /// The APK's name in files/updates/ once downloaded, or why it is not.
    downloaded: Option<Result<String, String>>,
}

/// What the card says, its buttons with the main one first, and how far a download is.
pub struct Card {
    pub title: String,
    pub body: String,
    /// What is new, a line each.
    pub news: Vec<String>,
    pub buttons: &'static [&'static str],
    pub progress: Option<f32>,
}

#[derive(Default)]
pub struct Offer {
    started: bool,
    stage: Option<Stage>,
    shared: Arc<Mutex<Shared>>,
    cancel: Arc<AtomicBool>,
}

fn updates() -> PathBuf {
    crate::logging::private_home().join("updates")
}

/// Written by Later: the time (Unix seconds) before which the card does not come by itself.
fn later() -> PathBuf {
    crate::logging::private_home().join("update-later")
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The version this app updates from; none for a build that must not become a release.
fn current() -> Option<String> {
    if let Some(pretend) = std::env::var("STARLING_UPDATE_TEST")
        .ok()
        .filter(|v| !v.is_empty())
    {
        return Some(pretend);
    }
    match crate::android::app_version() {
        Some((version, true)) if starling_account::CLIENT_ID.is_empty() => Some(version),
        _ => None,
    }
}

/// A repository's latest release, as GitHub's API serves it.
fn latest(url: &str, current: &str) -> Result<serde_json::Value, String> {
    let text = ureq::get(url)
        .set("User-Agent", &format!("DogeClient/{current}"))
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(15))
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// The newest release on GitHub, when it is newer than `current` and has its APK: every
/// repository asked, an error only when none answered.
fn check(current: &str) -> Result<Option<Release>, String> {
    let mut found = Vec::new();
    let mut errors = Vec::new();
    for repository in releases::REPOSITORIES {
        match latest(&releases::latest_url(repository), current) {
            Ok(release) => found.extend(releases::update_in(&release, current)),
            Err(e) => errors.push(format!("{repository}: {e}")),
        }
    }
    if errors.len() == releases::REPOSITORIES.len() {
        return Err(errors.join("; "));
    }
    Ok(releases::newest(found))
}

/// The release's APK into files/updates/, checked; its name there.
fn download(
    release: &Release,
    shared: &Mutex<Shared>,
    cancel: &AtomicBool,
) -> Result<String, String> {
    let ok = |n: &str| {
        !n.is_empty()
            && n.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    };
    if !ok(&release.name) || !release.url.starts_with("https://") {
        return Err(format!(
            "the release's APK is named oddly: {}",
            release.name
        ));
    }
    let dir = updates();
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let part = dir.join(format!("{}.part", release.name));
    // No limit on the whole download (a slow network), only on each wait.
    let response = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(30))
        .build()
        .get(&release.url)
        .call()
        .map_err(|e| e.to_string())?;
    let total = response
        .header("Content-Length")
        .and_then(|l| l.parse().ok())
        .unwrap_or(release.size);
    shared.lock().unwrap_or_else(PoisonError::into_inner).total = total;
    let mut body = response.into_reader();
    let mut file = std::fs::File::create(&part).map_err(|e| format!("{}: {e}", part.display()))?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    let mut done = 0;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Cancelled.".into());
        }
        let n = body.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        file.write_all(&buffer[..n])
            .map_err(|e| format!("{}: {e}", part.display()))?;
        done += n as u64;
        shared.lock().unwrap_or_else(PoisonError::into_inner).done = done;
    }
    file.sync_all().map_err(|e| e.to_string())?;
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if release.sha256.as_ref().is_some_and(|want| *want != got) || done == 0 {
        let _ = std::fs::remove_file(&part);
        return Err("The download came out damaged. Try again.".into());
    }
    std::fs::rename(&part, dir.join(&release.name)).map_err(|e| e.to_string())?;
    Ok(release.name.clone())
}

impl Offer {
    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn look(&self, current: String, asked: bool) {
        let shared = self.shared.clone();
        let _ = std::thread::Builder::new()
            .name("update check".into())
            .spawn(move || {
                let found = check(&current);
                let mut shared = shared.lock().unwrap_or_else(PoisonError::into_inner);
                match found {
                    Ok(release) => {
                        if let Some(r) = &release {
                            log::info!("Doge Client {} is out (this is {current})", r.version);
                        } else if asked {
                            shared.said = Some("You have the latest version.");
                        }
                        shared.release = release;
                    }
                    Err(e) => {
                        log::info!("Doge Client: could not look for a newer version: {e}");
                        if asked {
                            shared.said =
                                Some("Could not look for updates. Check your connection.");
                        }
                    }
                }
            });
    }

    /// The player asks for it, whatever they answered before. What to say meanwhile.
    pub fn check_now(&mut self) -> &'static str {
        let Some(current) = current() else {
            return "This build does not update by itself.";
        };
        self.started = true;
        self.cancel.store(false, Ordering::Relaxed);
        self.look(current, true);
        "Looking for updates…"
    }

    /// Once at start (the check, in the background), then what came of the check or the download.
    /// An answer to `check_now` with nothing to offer.
    pub fn poll(&mut self) -> Option<&'static str> {
        if !self.started {
            self.started = true;
            // An update installed, or one left: the APK goes.
            let _ = std::fs::remove_dir_all(updates());
            let until = std::fs::read_to_string(later())
                .ok()
                .and_then(|t| t.trim().parse::<u64>().ok());
            if until.is_none_or(|t| now() >= t)
                && let Some(current) = current()
            {
                self.look(current, false);
            }
            return None;
        }
        let mut shared = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
        if self.stage.is_none() && shared.release.is_some() && !self.cancel.load(Ordering::Relaxed)
        {
            self.stage = Some(Stage::Ask);
        }
        if self.stage == Some(Stage::Downloading)
            && let Some(result) = shared.downloaded.take()
        {
            self.stage = Some(match result {
                Ok(name) if crate::android::install_update(&name) => Stage::Installing,
                Ok(_) => Stage::Failed("Android has no installer that takes the update.".into()),
                Err(e) => Stage::Failed(e),
            });
        }
        shared.said.take()
    }

    pub fn shown(&self) -> bool {
        self.stage.is_some()
    }

    pub fn card(&self) -> Option<Card> {
        let stage = self.stage.as_ref()?;
        let shared = self.shared();
        let release = shared.release.as_ref()?;
        let version = &release.version;
        let mb = |bytes: u64| format!("{:.0}", bytes as f64 / 1_000_000.0);
        let total = shared.total.max(release.size);
        let mut card = Card {
            title: format!("Doge Client {version} is ready"),
            body: format!(
                "{} MB. Your worlds and settings stay as they are.",
                mb(release.size)
            ),
            news: release.news.clone(),
            buttons: &["Update", "Later"],
            progress: None,
        };
        match stage {
            Stage::Ask => {}
            Stage::Downloading => {
                card.title = format!("Downloading Doge Client {version}");
                card.body = format!("{} of {} MB", mb(shared.done), mb(total));
                card.buttons = &["Cancel"];
                card.progress = Some((shared.done as f32 / total.max(1) as f32).clamp(0.0, 1.0));
            }
            Stage::Installing => {
                card.title = "One last tap".into();
                card.body = "Android asks you to confirm the update. The first time, it also asks \
                             to allow installs from Doge Client. Then open Doge Client again."
                    .into();
                card.news.clear();
                card.buttons = &["Install", "Later"];
            }
            Stage::Failed(e) => {
                card.title = "The update did not download".into();
                card.body = e.clone();
                card.news.clear();
                card.buttons = &["Try again", "Later"];
            }
        }
        Some(card)
    }

    /// The `button` of the card (its place in `Card::buttons`).
    pub fn press(&mut self, button: usize) {
        let release = self.shared().release.clone();
        match (self.stage.clone(), button, release) {
            (Some(Stage::Ask | Stage::Failed(_)), 0, Some(release)) => {
                self.stage = Some(Stage::Downloading);
                // A flag of its own: one cancelled a moment ago may still be reading.
                self.cancel = Arc::default();
                let (shared, cancel) = (self.shared.clone(), self.cancel.clone());
                {
                    let mut s = self.shared();
                    s.done = 0;
                    s.downloaded = None;
                }
                let _ = std::thread::Builder::new()
                    .name("update download".into())
                    .spawn(move || {
                        let result = download(&release, &shared, &cancel);
                        if cancel.load(Ordering::Relaxed) {
                            return;
                        }
                        if let Err(e) = &result {
                            log::warn!("Doge Client: the update did not download: {e}");
                        }
                        shared
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .downloaded = Some(result);
                    });
            }
            (Some(Stage::Installing), 0, Some(release)) => {
                if !crate::android::install_update(&release.name) {
                    self.stage = Some(Stage::Failed(
                        "Android has no installer that takes the update.".into(),
                    ));
                }
            }
            // A download stopped: the question again.
            (Some(Stage::Downloading), ..) => {
                self.cancel.store(true, Ordering::Relaxed);
                self.stage = Some(Stage::Ask);
            }
            _ => {
                let _ = std::fs::write(later(), (now() + LATER.as_secs()).to_string());
                self.cancel.store(true, Ordering::Relaxed);
                self.stage = None;
            }
        }
    }
}
