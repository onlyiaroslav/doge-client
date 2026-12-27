//! Doge Client's libraries of mods, brought from the launcher so that Play is all that is left to
//! do: a mod of the catalog's library from the store ([`fetch`]), and Doge Client's own official
//! mods ([`OfficialMod`]), which are no part of the game: the app carries their list alone.
//!
//! An official mod is two files of this game build's release: its package, which goes where the
//! game looks for native mods, and its library, kept where the game's Compile keeps the ones it
//! downloads (starling/native_builds.rs). The app itself says the SHA-256 of both
//! (`assets/official-mods.json`, packaging/android/official_mods.py): a file that is not the one
//! this app was built with is refused, whoever serves it.
use crate::starling_store::{self as store, Library};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use sunrise_mod_package::mod_list::{ModList, NATIVE_DIR};

/// The game's folder for the libraries it downloads, in its private `native` folder.
const LIBRARIES: &str = "native/store-libs";
/// In `native`: a mod came since the game last put its libraries together
/// (`native_libs_at_start`).
const CAME: &str = "native/came";
/// No file here is near this.
const LARGEST: u64 = 256 << 20;

/// What a download has done, from 0 to 1. An error stops it: the player's own Cancel.
pub type Report<'a> = &'a dyn Fn(f32) -> Result<(), String>;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Package {
    pub sha256: String,
    pub size: u64,
}

/// An official mod as the app carries it: which files are its own.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct OfficialMod {
    pub id: String,
    pub version: String,
    /// Its name and what it does, for the launcher's page: by language (`doge_language`).
    pub name: String,
    pub about: BTreeMap<String, String>,
    pub package: Package,
    pub library: Library,
}

/// How an official mod stands on the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Absent,
    /// Another build's, which this game does not open: an update of the app needs its own.
    Outdated,
    Installed,
}

/// The official mods this app was built with; none in a build made without them.
pub fn official() -> &'static [OfficialMod] {
    static LIST: OnceLock<Vec<OfficialMod>> = OnceLock::new();
    LIST.get_or_init(|| {
        crate::platform::asset("official-mods.json")
            .and_then(|json| read(&json, store::own_build()?))
            .unwrap_or_default()
    })
}

fn read(json: &[u8], build: &str) -> Option<Vec<OfficialMod>> {
    let mods: Vec<OfficialMod> = serde_json::from_slice(json).ok()?;
    let sound = |m: &OfficialMod| {
        m.library.is_for(build) && m.library.id == m.id && m.library.source == m.package.sha256
    };
    mods.iter().all(sound).then_some(mods)
}

impl OfficialMod {
    /// What it does, in the language chosen, or else in English.
    pub fn about(&self) -> &str {
        let (code, _) = crate::doge_language::LANGUAGES[crate::doge_language::chosen()];
        let about = self.about.get(code).or_else(|| self.about.get("en_us"));
        about.map_or("", String::as_str)
    }

    fn package_in(&self, game: &Path) -> PathBuf {
        game.join(NATIVE_DIR).join(format!("{}.smod", self.id))
    }

    pub fn state(&self, game: &Path, private: &Path) -> State {
        let package = self.package_in(game);
        if !package.is_file() {
            return State::Absent;
        }
        let library = private.join(LIBRARIES).join(&self.library.file);
        if sha256(&package).as_deref() == Some(self.package.sha256.as_str()) && library.is_file() {
            State::Installed
        } else {
            State::Outdated
        }
    }

    /// Downloads the mod and turns it on: it plays from the next Play.
    pub fn install(&self, game: &Path, private: &Path, report: Report<'_>) -> Result<(), String> {
        let tag = store::mods_tag(self.library.identity.split(' ').next().unwrap_or_default());
        let to = self.package_in(game);
        // The library first: a package without it is a mod that does not play.
        let share = self.library.size as f32 / (self.library.size + self.package.size) as f32;
        keep(&self.library, store::OFFICIAL_REPO, private, &|done| {
            report(done * share)
        })?;
        let url = store::download(store::OFFICIAL_REPO, &tag, &format!("{}.smod", self.id));
        let Package { sha256, size } = &self.package;
        download(&url, &to, *size, sha256, &|done| {
            report(share + done * (1.0 - share))
        })?;
        let mut list = ModList::load(game);
        if list.disabled.remove(&self.id) {
            list.save(game)
                .map_err(|e| format!("The mod could not be turned on: {e}"))?;
        }
        came(private)
    }

    /// The mod off the phone; what the player chose in it stays, for the next time.
    pub fn remove(&self, game: &Path, private: &Path) -> Result<(), String> {
        let library = private.join(LIBRARIES).join(&self.library.file);
        let _ = std::fs::remove_file(library);
        match std::fs::remove_file(self.package_in(game)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                Err(format!("The mod could not be removed: {e}"))
            }
            _ => Ok(()),
        }
    }
}

/// The library of the catalog's mod in `package` (its `.smod`), for this game build: whether the
/// store has it.
pub fn fetch(package: &Path, private: &Path, report: Report<'_>) -> Result<bool, String> {
    let source = match sunrise_mod_package::horizon::origin(package) {
        Some(listed) => listed,
        None => sha256(package).ok_or("The mod's file can't be read.")?,
    };
    let job = store::job_of(&source, crate::starling_releases::process_abi());
    let Some(library) = store::own_index().and_then(|index| index.mods.get(&job)) else {
        return Ok(false);
    };
    keep(library, store::STORE_REPO, private, report)?;
    came(private)?;
    Ok(true)
}

/// Whether a mod came since the last start of the game, which then puts its libraries together
/// again; asked once.
pub fn take_came(private: &Path) -> bool {
    std::fs::remove_file(private.join(CAME)).is_ok()
}

fn came(private: &Path) -> Result<(), String> {
    write(&private.join(CAME), b"")
}

/// `library`, from `repo`, beside the ones the game downloaded, with the row it knows it by.
fn keep(library: &Library, repo: &str, private: &Path, report: Report<'_>) -> Result<(), String> {
    let folder = private.join(LIBRARIES);
    let to = folder.join(&library.file);
    let build = library.identity.split(' ').next().unwrap_or_default();
    let url = store::download(repo, &library.release_in(build), &library.file);
    download(&url, &to, library.size, &library.sha256, report)?;
    let row = serde_json::to_vec(library).map_err(|e| e.to_string())?;
    write(&folder.join(format!("{}.json", library.job)), &row)
}

fn write(to: &Path, bytes: &[u8]) -> Result<(), String> {
    let io = |e: std::io::Error| format!("{}: {e}", to.display());
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder).map_err(io)?;
    }
    std::fs::write(to, bytes).map_err(io)
}

fn sha256(path: &Path) -> Option<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut std::fs::File::open(path).ok()?, &mut hash).ok()?;
    Some(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// The file at `url` into `to`, once it is the one whose SHA-256 is `want`; not asked for again
/// when it is there already.
fn download(url: &str, to: &Path, size: u64, want: &str, report: Report<'_>) -> Result<(), String> {
    if sha256(to).as_deref() == Some(want) {
        return report(1.0);
    }
    let response = ureq::AgentBuilder::new()
        .https_only(true)
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .build()
        .get(url)
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => "This mod isn't online yet. Try again later.".to_owned(),
            ureq::Error::Status(code, _) => format!("GitHub answered with error {code}."),
            ureq::Error::Transport(_) => "No connection to GitHub.".to_owned(),
        })?;
    receive(response.into_reader(), to, size, want, report)
}

fn receive(
    mut body: impl Read,
    to: &Path,
    size: u64,
    want: &str,
    report: Report<'_>,
) -> Result<(), String> {
    if size == 0 || size > LARGEST {
        return Err("The mod's list is damaged.".into());
    }
    let part = to.with_extension("part");
    write(&part, b"")?;
    let done = (|| {
        let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        let mut buffer = vec![0; 128 << 10];
        let mut have = 0u64;
        loop {
            let n = body.read(&mut buffer).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            have += n as u64;
            if have > size {
                break;
            }
            hash.update(&buffer[..n]);
            file.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
            report(have as f32 / size as f32)?;
        }
        let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if have != size || got != want {
            return Err("The download is not this mod's file. Try again.".to_owned());
        }
        std::fs::rename(&part, to).map_err(|e| e.to_string())
    })();
    if done.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILD: &str = "0123456789012345678901234567890123456789";

    fn sha(bytes: &[u8]) -> String {
        let hash = Sha256::digest(bytes);
        hash.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn listed(package: &[u8], library: &[u8]) -> serde_json::Value {
        let source = sha(package);
        let job = store::job_of(&source, "arm64-v8a");
        serde_json::json!([{
            "id": "doge_x", "version": "1.0.0", "name": "X", "about": {"en_us": "Does x."},
            "package": {"sha256": source, "size": package.len()},
            "library": {
                "id": "doge_x", "version": "1.0.0", "source": source, "abi": "arm64-v8a",
                "job": job, "file": format!("{job}.so"), "library": "libdoge_x.so",
                "sha256": sha(library), "size": library.len(),
                "identity": format!("{BUILD} doge_x 1.0.0 1.100.1 {source} none unwind"),
            },
        }])
    }

    #[test]
    fn a_list_for_another_build_or_with_a_strange_row_is_no_list() {
        let list = listed(b"package", b"library");
        let mods = read(list.to_string().as_bytes(), BUILD).unwrap();
        assert_eq!((mods.len(), mods[0].about()), (1, "Does x."));
        assert_eq!(read(list.to_string().as_bytes(), &"9".repeat(40)), None);
        let mut other = list.clone();
        other[0]["package"]["sha256"] = sha(b"another").into();
        assert_eq!(read(other.to_string().as_bytes(), BUILD), None);
        let mut climbs = list;
        climbs[0]["library"]["file"] = "../x.so".into();
        assert_eq!(read(climbs.to_string().as_bytes(), BUILD), None);
    }

    #[test]
    fn a_mod_is_absent_then_installed_then_outdated_by_another_app() {
        let (game, private) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (game, private) = (game.path(), private.path());
        let json = listed(b"package", b"library").to_string();
        let one = &read(json.as_bytes(), BUILD).unwrap()[0];
        assert_eq!(one.state(game, private), State::Absent);
        write(&one.package_in(game), b"package").unwrap();
        assert_eq!(one.state(game, private), State::Outdated, "no library");
        write(&private.join(LIBRARIES).join(&one.library.file), b"library").unwrap();
        assert_eq!(one.state(game, private), State::Installed);
        let json = listed(b"newer", b"library").to_string();
        let newer = &read(json.as_bytes(), BUILD).unwrap()[0];
        assert_eq!(newer.state(game, private), State::Outdated);
        one.remove(game, private).unwrap();
        assert_eq!(one.state(game, private), State::Absent);
        one.remove(game, private).unwrap();
    }

    #[test]
    fn only_the_very_file_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let to = folder.path().join("deep/mod.so");
        let go = |bytes: &[u8]| receive(bytes, &to, 5, &sha(b"right"), &|_| Ok(()));
        for wrong in [&b"wrong"[..], b"righ", b"right and more"] {
            assert!(go(wrong).is_err());
            assert!(!to.exists() && !to.with_extension("part").exists());
        }
        go(b"right").unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"right");
        // The player's Cancel leaves nothing behind.
        let other = folder.path().join("other");
        let stop = |_| Err("Cancelled".to_owned());
        assert!(receive(&b"right"[..], &other, 5, &sha(b"right"), &stop).is_err());
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
    }
}
