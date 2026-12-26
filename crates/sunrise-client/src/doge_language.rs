//! The language of Doge Client's own pages: the launcher and the menus Doge Client adds to the
//! game. English unless the player chose otherwise. Minecraft's language is the game's, in its
//! options.
//!
//! The launcher's texts are written in English where they are drawn. `translated` puts each into
//! the chosen language there, in the one place that draws the launcher's text, from
//! `assets/launcher/<code>.txt`: a line is `English = translation`, and `{}` stands for what
//! changes (a number, a name).
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// Each language's code and its own name, English first.
pub const LANGUAGES: [(&str, &str); 2] = [("en_us", "English"), ("it_it", "Italiano")];
const FILE: &str = "doge-language.txt";
/// The chosen one's place in `LANGUAGES`.
static CHOSEN: AtomicUsize = AtomicUsize::new(0);
/// The game folder the choice was read from.
static FOLDER: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Reads the choice kept in the game folder `dir`, once until another folder is asked for.
pub fn use_folder(dir: &Path) {
    let mut folder = FOLDER.lock().unwrap_or_else(|e| e.into_inner());
    if folder.as_deref() == Some(dir) {
        return;
    }
    let kept = std::fs::read_to_string(dir.join(FILE)).unwrap_or_default();
    CHOSEN.store(place(&kept), Ordering::Relaxed);
    *folder = Some(dir.to_owned());
}

fn place(code: &str) -> usize {
    let code = code.trim();
    LANGUAGES.iter().position(|l| l.0 == code).unwrap_or(0)
}

/// The chosen language's place in `LANGUAGES`.
pub fn chosen() -> usize {
    CHOSEN.load(Ordering::Relaxed)
}

/// The next language, kept in the folder given to `use_folder`.
pub fn choose_next() {
    let next = (chosen() + 1) % LANGUAGES.len();
    CHOSEN.store(next, Ordering::Relaxed);
    let folder = FOLDER.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(dir) = folder.as_deref()
        && let Err(e) = std::fs::write(dir.join(FILE), LANGUAGES[next].0)
    {
        log::warn!("Doge Client's language was not saved: {e}");
    }
}

/// A text with places to fill: what stands around them in English, and the translation.
struct Pattern {
    around: Vec<&'static str>,
    to: &'static str,
}

#[derive(Default)]
struct Table {
    whole: HashMap<&'static str, &'static str>,
    /// Those with the most text around their places first: the closest match wins.
    patterns: Vec<Pattern>,
}

impl Table {
    fn read(text: &'static str) -> Self {
        let mut table = Self::default();
        for (from, to) in text.lines().filter_map(|l| l.split_once(" = ")) {
            if from.contains("{}") {
                let around = from.split("{}").collect();
                table.patterns.push(Pattern { around, to });
            } else {
                table.whole.insert(from, to);
            }
        }
        let known = |p: &Pattern| p.around.iter().map(|s| s.len()).sum::<usize>();
        table.patterns.sort_by_key(|p| std::cmp::Reverse(known(p)));
        table
    }

    fn find(&self, text: &str) -> Option<String> {
        if let Some(to) = self.whole.get(text) {
            return Some((*to).to_owned());
        }
        self.patterns.iter().find_map(|p| {
            let filled = p.filled(text)?;
            let mut out = String::new();
            let mut filled = filled.into_iter();
            for (i, part) in p.to.split("{}").enumerate() {
                if i > 0 {
                    // What fills a place can be one of the launcher's own words.
                    let value = filled.next().unwrap_or_default();
                    out.push_str(self.whole.get(value).copied().unwrap_or(value));
                }
                out.push_str(part);
            }
            Some(out)
        })
    }
}

impl Pattern {
    /// What fills this pattern's places in `text`; none where it is another text.
    fn filled<'t>(&self, text: &'t str) -> Option<Vec<&'t str>> {
        let (first, rest) = self.around.split_first()?;
        let (last, middle) = rest.split_last()?;
        let mut left = text.strip_prefix(first)?.strip_suffix(last)?;
        let mut filled = Vec::with_capacity(rest.len());
        for part in middle {
            let (value, after) = left.split_once(part)?;
            filled.push(value);
            left = after;
        }
        filled.push(left);
        filled.iter().all(|v| !v.is_empty()).then_some(filled)
    }
}

fn table() -> &'static Table {
    static ITALIAN: OnceLock<Table> = OnceLock::new();
    ITALIAN.get_or_init(|| Table::read(include_str!("../assets/launcher/it_it.txt")))
}

/// `text` in the chosen language; as it is in English, or where it has no translation.
pub fn translated(text: &str) -> Cow<'_, str> {
    /// Texts looked up before: the same ones are drawn every frame.
    static SEEN: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);
    if chosen() == 0 || text.is_empty() {
        return Cow::Borrowed(text);
    }
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let seen = seen.get_or_insert_default();
    if let Some(found) = seen.get(text) {
        return found.clone().map_or(Cow::Borrowed(text), Cow::Owned);
    }
    // Downloads count through thousands of texts.
    if seen.len() > 4096 {
        seen.clear();
    }
    let found = table().find(text);
    seen.insert(text.to_owned(), found.clone());
    found.map_or(Cow::Borrowed(text), Cow::Owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_texts_patterns_and_the_words_inside_them() {
        let find = |t: &str| table().find(t);
        assert_eq!(find("Settings").as_deref(), Some("Impostazioni"));
        assert_eq!(find("Profile 3 v").as_deref(), Some("Profilo 3 v"));
        assert_eq!(find("Step 2 of 5").as_deref(), Some("Passo 2 di 5"));
        // The closest pattern, not the first that fits.
        let run = "Minecraft 26.3, profile 1, Steve";
        let to = "Minecraft 26.3, profilo 1, Steve";
        assert_eq!(find(run).as_deref(), Some(to));
        assert_eq!(find("Light Mode ›").as_deref(), Some("Tema chiaro ›"));
        assert_eq!(find("Steve"), None);
        assert_eq!(find("Profile "), None);
        assert_eq!(find(""), None);
    }

    /// Every line is read, once, and its translation has as many places.
    #[test]
    fn every_line_is_a_translation() {
        let mut seen = std::collections::HashSet::new();
        for line in include_str!("../assets/launcher/it_it.txt").lines() {
            let (from, to) = line.split_once(" = ").expect(line);
            assert!(seen.insert(from), "twice: {from}");
            assert!(!to.trim().is_empty() && !to.contains(" = "), "{line}");
            let places = |t: &str| t.matches("{}").count();
            assert_eq!(places(from), places(to), "{line}");
        }
    }

    #[test]
    fn english_until_chosen_and_kept_in_the_folder() {
        assert_eq!(LANGUAGES[place("")].0, "en_us");
        assert_eq!(LANGUAGES[place("xx_xx")].0, "en_us");
        assert_eq!(LANGUAGES[place("it_it\n")].0, "it_it");
    }
}
