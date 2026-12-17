//! The last dictated texts, and those pinned by the user.

use std::{
    io::{self, ErrorKind},
    path::PathBuf,
    sync::{Mutex, PoisonError},
};

use serde::{Deserialize, Serialize};

use crate::json_file;

const MAX_PINNED: usize = 10;
/// Besides the pinned ones.
const MAX_RECENT: usize = 15;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictatedText {
    pub id: String,
    pub text: String,
    pub is_pinned: bool,
    /// RFC 3339.
    pub updated_at: String,
}

/// From the most to the least recent.
type Texts = Vec<DictatedText>;

pub struct History {
    path: PathBuf,
    /// Held from reading to writing, so that no change is lost.
    access: Mutex<()>,
}

impl History {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            access: Mutex::new(()),
        }
    }

    pub fn list(&self) -> Result<Texts, String> {
        let _access = self.access.lock().unwrap_or_else(PoisonError::into_inner);
        self.read()
    }

    /// Adds a text or replaces the one with the same `id`. It becomes the most recent.
    pub fn save(&self, id: &str, text: &str) -> Result<Texts, String> {
        self.change(|texts| {
            let is_pinned = take(texts, id).is_some_and(|previous| previous.is_pinned);
            let saved = DictatedText {
                id: id.to_owned(),
                text: text.to_owned(),
                is_pinned,
                updated_at: chrono::Local::now().to_rfc3339(),
            };
            texts.insert(0, saved);
            Ok(())
        })
    }

    pub fn set_pinned(&self, id: &str, is_pinned: bool) -> Result<Texts, String> {
        self.change(|texts| {
            let others = texts.iter().filter(|text| text.is_pinned && text.id != id);
            if is_pinned && others.count() >= MAX_PINNED {
                return Err(format!(
                    "Você já fixou {MAX_PINNED} ditados. Desafixe um para fixar outro."
                ));
            }
            if is_pinned {
                if let Some(text) = texts.iter_mut().find(|text| text.id == id) {
                    text.is_pinned = true;
                }
            } else if let Some(mut text) = take(texts, id) {
                // First, or an old one would be dropped as soon as it is unpinned.
                text.is_pinned = false;
                texts.insert(0, text);
            }
            Ok(())
        })
    }

    pub fn delete(&self, id: &str) -> Result<Texts, String> {
        self.change(|texts| {
            take(texts, id);
            Ok(())
        })
    }

    /// Keeps the pinned ones.
    pub fn clear(&self) -> Result<Texts, String> {
        self.change(|texts| {
            texts.retain(|text| text.is_pinned);
            Ok(())
        })
    }

    fn change(
        &self,
        apply: impl FnOnce(&mut Texts) -> Result<(), String>,
    ) -> Result<Texts, String> {
        let _access = self.access.lock().unwrap_or_else(PoisonError::into_inner);
        let mut texts = self.read()?;
        apply(&mut texts)?;
        let mut recent = 0;
        texts.retain(|text| {
            recent += usize::from(!text.is_pinned);
            text.is_pinned || recent <= MAX_RECENT
        });
        json_file::write(&self.path, &texts)
            .map_err(|error| format!("Não foi possível salvar o histórico do ditado: {error}"))?;
        Ok(texts)
    }

    fn read(&self) -> Result<Texts, String> {
        match json_file::read(&self.path) {
            Ok(texts) => Ok(texts),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Texts::new()),
            Err(error) if is_damaged(&error) => {
                // Out of the way, but not lost.
                let _ = std::fs::rename(&self.path, self.path.with_extension("damaged.json"));
                Ok(Texts::new())
            }
            Err(error) => Err(format!(
                "Não foi possível ler o histórico do ditado: {error}"
            )),
        }
    }
}

fn is_damaged(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::InvalidData | ErrorKind::UnexpectedEof
    )
}

fn take(texts: &mut Texts, id: &str) -> Option<DictatedText> {
    let index = texts.iter().position(|text| text.id == id)?;
    Some(texts.remove(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history() -> (tempfile::TempDir, History) {
        let dir = tempfile::tempdir().unwrap();
        let history = History::new(dir.path().join("dictations.json"));
        (dir, history)
    }

    fn ids(texts: &[DictatedText]) -> Vec<&str> {
        texts.iter().map(|text| text.id.as_str()).collect()
    }

    #[test]
    fn keeps_15_recent_texts_besides_10_pinned() {
        let (_dir, history) = history();
        for index in 0..10 {
            let id = format!("pinned-{index}");
            history.save(&id, "fixo").unwrap();
            history.set_pinned(&id, true).unwrap();
        }
        for index in 0..20 {
            history.save(&format!("recent-{index}"), "novo").unwrap();
        }

        let texts = history.list().unwrap();

        let (pinned, recent): (Vec<_>, Vec<_>) = texts.into_iter().partition(|text| text.is_pinned);
        assert_eq!((pinned.len(), recent.len()), (10, 15));
        assert_eq!(recent[0].id, "recent-19");
        assert_eq!(recent[14].id, "recent-5");
    }

    #[test]
    fn refuses_the_11th_pin() {
        let (_dir, history) = history();
        for index in 0..11 {
            history.save(&index.to_string(), "texto").unwrap();
        }
        for index in 0..10 {
            history.set_pinned(&index.to_string(), true).unwrap();
        }

        assert!(history.set_pinned("10", true).is_err());
        assert!(history.set_pinned("3", true).is_ok());
        assert_eq!(history.list().unwrap().len(), 11);
    }

    #[test]
    fn saving_again_replaces_the_text_and_keeps_the_pin() {
        let (_dir, history) = history();
        history.save("a", "um").unwrap();
        history.set_pinned("a", true).unwrap();
        history.save("b", "outro").unwrap();

        let texts = history.save("a", "um dois").unwrap();

        assert_eq!(ids(&texts), ["a", "b"]);
        assert_eq!(texts[0].text, "um dois");
        assert!(texts[0].is_pinned);
    }

    #[test]
    fn an_old_text_survives_being_unpinned() {
        let (_dir, history) = history();
        history.save("old", "texto").unwrap();
        history.set_pinned("old", true).unwrap();
        for index in 0..15 {
            history.save(&index.to_string(), "texto").unwrap();
        }

        let texts = history.set_pinned("old", false).unwrap();

        assert_eq!(texts.len(), 15);
        assert_eq!(texts[0].id, "old");
    }

    #[test]
    fn clearing_keeps_the_pinned_ones() {
        let (_dir, history) = history();
        for id in ["a", "b", "c"] {
            history.save(id, "texto").unwrap();
        }
        history.set_pinned("b", true).unwrap();

        assert_eq!(ids(&history.clear().unwrap()), ["b"]);
        assert!(history.delete("b").unwrap().is_empty());
    }

    #[test]
    fn a_damaged_file_is_set_aside() {
        let (dir, history) = history();
        std::fs::write(dir.path().join("dictations.json"), "[{").unwrap();

        assert!(history.list().unwrap().is_empty());
        assert_eq!(history.save("a", "texto").unwrap().len(), 1);
        assert!(dir.path().join("dictations.damaged.json").exists());
    }
}
