//! What was important in a recording, written by an AI from its transcript.

use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
};

use chrono::{Local, SecondsFormat};
use serde::{Deserialize, Serialize};

use crate::{
    i18n::{fill, tr},
    library::{Library, LibraryError, TrackKind},
    transcription::transcript::Line,
};

mod anthropic;
mod common;
mod deepseek;
mod openai;
mod openrouter;

pub const VERSION: u32 = 1;

/// Who writes the summaries, with the account of the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    OpenAi,
    Anthropic,
    DeepSeek,
    OpenRouter,
}

impl Provider {
    /// The ones that seem able to make a summary, newest first.
    pub fn list_models(self, key: &str) -> Result<Vec<ProviderModel>, SummaryError> {
        match self {
            Self::OpenAi => openai::list_models(key),
            Self::Anthropic => anthropic::list_models(key),
            Self::DeepSeek => deepseek::list_models(key),
            Self::OpenRouter => openrouter::list_models(key),
        }
    }

    pub fn summarize(
        self,
        key: &str,
        model: &str,
        title: &str,
        lines: &[Line],
    ) -> Result<Content, SummaryError> {
        match self {
            Self::OpenAi => openai::summarize(key, model, title, lines),
            Self::Anthropic => anthropic::summarize(key, model, title, lines),
            Self::DeepSeek => deepseek::summarize(key, model, title, lines),
            Self::OpenRouter => openrouter::summarize(key, model, title, lines),
        }
    }

    /// Asks for the summary of a fixed sentence, to know whether the model can make one.
    pub fn check_model(self, key: &str, model: &str) -> Result<(), SummaryError> {
        let line = Line {
            kind: TrackKind::Microphone,
            start: 0.0,
            end: 1.0,
            text: "Let's meet on Friday at ten.".to_owned(),
        };
        self.summarize(key, model, "Test", &[line]).map(drop)
    }
}

/// Mirrors `Summary` in src/lib/use-summary.ts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub version: u32,
    pub provider: Provider,
    pub model: String,
    /// RFC 3339, with the local offset.
    pub created_at: String,
    #[serde(flatten)]
    pub content: Content,
}

/// Plain text, in the language of the conversation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Content {
    pub overview: String,
    /// The ones that fit the conversation. A casual one may have none.
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub bullets: Vec<String>,
}

/// A model that the account of the user can use. Mirrors `ProviderModel` in src/lib/use-summary.ts.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderModel {
    pub id: String,
    /// `YYYY-MM-DD`, once it is announced.
    pub shutdown_date: Option<String>,
}

/// Never has the answer of the provider, which may show a part of the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummaryError {
    InvalidKey,
    Country,
    NoCredit,
    TooManyRequests,
    Offline,
    ModelGone,
    /// It exists, but does something else or cannot take the whole transcript.
    ModelUnfit,
    /// No company runs it without collecting data.
    NoHost,
    Refused,
    BadAnswer,
    NotConnected,
    /// The system did not give or keep the key.
    Vault,
    NoSpeech,
    Other,
}

impl SummaryError {
    /// For the user. `model` is the one that was asked.
    pub fn message(self, model: &str) -> String {
        let catalog = tr();
        let text = match self {
            Self::InvalidKey => catalog.summary_invalid_key,
            Self::Country => catalog.summary_country,
            Self::NoCredit => catalog.summary_no_credit,
            Self::TooManyRequests => catalog.summary_too_many_requests,
            Self::Offline => catalog.summary_offline,
            Self::ModelGone => catalog.summary_model_gone,
            Self::ModelUnfit => catalog.summary_model_unfit,
            Self::NoHost => catalog.summary_no_host,
            Self::Refused => catalog.summary_refused,
            Self::BadAnswer => catalog.summary_bad_answer,
            Self::NotConnected => catalog.summary_not_connected,
            Self::Vault => catalog.summary_vault,
            Self::NoSpeech => catalog.summary_no_speech,
            Self::Other => catalog.summary_failed,
        };
        fill(text, &[("model", &model)])
    }
}

/// What the interface shows of the summaries being made. Kept only while the app is open. Mirrors
/// `SummaryState` in src/lib/use-summary.ts.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SummaryState {
    /// The recording sent to the provider.
    pub active: Option<String>,
    pub queued: Vec<String>,
    /// The last one of each recording, until it is asked again.
    pub errors: HashMap<String, Failure>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    pub message: String,
    /// Whether only another model can solve it.
    pub needs_model: bool,
}

pub trait SummaryObserver: Send + Sync {
    fn state_changed(&self, state: &SummaryState);
    fn saved(&self, id: &str);
    /// Of a summary that the user did not ask for, and so may not be looking at.
    fn failed_alone(&self, message: &str);
}

/// What the user chose.
pub struct Options {
    pub provider: Provider,
    pub model: String,
}

type Summarize =
    dyn Fn(Provider, &str, &str, &str, &[Line]) -> Result<Content, SummaryError> + Send + Sync;

/// What the summaries need from outside.
pub struct Backend {
    /// `None` when there is no provider.
    pub options: Box<dyn Fn() -> Option<Options> + Send + Sync>,
    pub key: Box<dyn Fn(Provider) -> Result<String, SummaryError> + Send + Sync>,
    /// Receives the key, the model, the title and what was said.
    pub summarize: Box<Summarize>,
}

/// Makes one summary at a time, away from the interface.
pub struct Summarizer {
    shared: Arc<Shared>,
}

struct Shared {
    library: Library,
    observer: Arc<dyn SummaryObserver>,
    backend: Backend,
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    queue: VecDeque<Job>,
    /// `None` also when it was cancelled, even if the provider did not answer yet.
    active: Option<Job>,
    errors: HashMap<String, Failure>,
    /// Of the last request. Tells a request from another for the same recording.
    last_number: u64,
}

#[derive(Clone, PartialEq)]
struct Job {
    number: u64,
    id: String,
    is_automatic: bool,
}

impl State {
    fn visible(&self) -> SummaryState {
        SummaryState {
            active: self.active.as_ref().map(|job| job.id.clone()),
            queued: self.queue.iter().map(|job| job.id.clone()).collect(),
            errors: self.errors.clone(),
        }
    }
}

impl Summarizer {
    pub fn new(library: Library, observer: Arc<dyn SummaryObserver>, backend: Backend) -> Self {
        let shared = Arc::new(Shared {
            library,
            observer,
            backend,
            state: Mutex::default(),
            changed: Condvar::new(),
        });
        let worker = shared.clone();
        std::thread::spawn(move || loop {
            worker.make_next();
        });
        Self { shared }
    }

    /// Nothing happens when it was already asked, because each one costs money.
    pub fn request(&self, id: &str, is_automatic: bool) {
        let mut state = self.shared.lock();
        if state
            .active
            .iter()
            .chain(&state.queue)
            .any(|job| job.id == id)
        {
            return;
        }
        state.errors.remove(id);
        state.last_number += 1;
        let number = state.last_number;
        state.queue.push_back(Job {
            number,
            id: id.to_owned(),
            is_automatic,
        });
        self.shared.changed.notify_all();
        self.shared.show(state);
    }

    /// What the provider still answers is ignored.
    pub fn cancel(&self, id: &str) {
        let mut state = self.shared.lock();
        state.queue.retain(|job| job.id != id);
        state.active.take_if(|job| job.id == id);
        self.shared.show(state);
    }

    pub fn state(&self) -> SummaryState {
        self.shared.lock().visible()
    }
}

/// Why a summary was not made.
enum Problem {
    /// The recording is no longer there.
    Deleted,
    Provider(SummaryError, String),
    /// Text for the user.
    Failed(String),
}

impl From<SummaryError> for Problem {
    fn from(error: SummaryError) -> Self {
        Self::Provider(error, String::new())
    }
}

impl From<LibraryError> for Problem {
    fn from(error: LibraryError) -> Self {
        match error {
            LibraryError::NotFound => Self::Deleted,
            LibraryError::Io(error) => {
                Self::Failed(fill(tr().summary_not_saved, &[("error", &error)]))
            }
            other => Self::Failed(other.to_string()),
        }
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lets go of the state before telling about it.
    fn show(&self, state: MutexGuard<'_, State>) {
        let visible = state.visible();
        drop(state);
        self.observer.state_changed(&visible);
    }

    /// Waits for a request and answers it.
    fn make_next(&self) {
        let mut state = self.lock();
        let job = loop {
            if let Some(job) = state.queue.pop_front() {
                break job;
            }
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        };
        state.active = Some(job.clone());
        self.show(state);

        let result = self.make(&job.id);

        // Held while saving, so that a cancelled one is never saved.
        let mut state = self.lock();
        if state.active.as_ref() != Some(&job) {
            return;
        }
        let result = result.and_then(|summary| Ok(self.library.save_summary(&job.id, &summary)?));
        if result.is_ok() {
            // Still active, so that no one asks for it again before knowing that it is there.
            drop(state);
            self.observer.saved(&job.id);
            state = self.lock();
        }
        state.active.take_if(|active| *active == job);
        let failure = result.err().and_then(|problem| describe(problem, &job));
        if let Some(failure) = &failure {
            state.errors.insert(job.id.clone(), failure.clone());
        }
        self.show(state);

        if let (Some(failure), true) = (failure, job.is_automatic) {
            let title = self.library.load(&job.id).map(|metadata| metadata.title);
            self.observer.failed_alone(&fill(
                tr().summary_failed_alone,
                &[
                    ("error", &failure.message),
                    // Last, because it may have anything in it.
                    ("title", &title.unwrap_or_default()),
                ],
            ));
        }
    }

    fn make(&self, id: &str) -> Result<Summary, Problem> {
        let metadata = self.library.load(id)?;
        let lines = self.library.load_transcript(id)?.lines;
        if lines.is_empty() {
            return Err(SummaryError::NoSpeech.into());
        }
        let Options { provider, model } =
            (self.backend.options)().ok_or(SummaryError::NotConnected)?;
        let key = (self.backend.key)(provider)?;
        let summarize = &self.backend.summarize;
        let content = summarize(provider, &key, &model, &metadata.title, &lines)
            .map_err(|error| Problem::Provider(error, model.clone()))?;
        Ok(Summary {
            version: VERSION,
            provider,
            model,
            created_at: Local::now().to_rfc3339_opts(SecondsFormat::Secs, false),
            content,
        })
    }
}

/// `None` when the user does not have to know.
fn describe(problem: Problem, job: &Job) -> Option<Failure> {
    match problem {
        Problem::Deleted => None,
        Problem::Provider(SummaryError::NoSpeech, _) if job.is_automatic => None,
        Problem::Provider(error, model) => Some(Failure {
            message: error.message(&model),
            needs_model: matches!(
                error,
                SummaryError::ModelGone | SummaryError::ModelUnfit | SummaryError::NoHost
            ),
        }),
        Problem::Failed(message) => Some(Failure {
            message,
            needs_model: false,
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        sync::mpsc::{channel, Receiver, Sender},
        time::{Duration, Instant},
    };

    use chrono::{Local, TimeZone};

    use super::*;
    use crate::{
        library::RecordingState, settings::AudioFormat, transcription::transcript::Transcript,
    };

    const PATIENCE: Duration = Duration::from_secs(5);

    #[derive(Debug, PartialEq)]
    enum Event {
        Saved(String),
        FailedAlone(String),
    }

    struct Observer(Mutex<Sender<Event>>);

    impl SummaryObserver for Observer {
        fn state_changed(&self, _: &SummaryState) {}
        fn saved(&self, id: &str) {
            let _ = self.0.lock().unwrap().send(Event::Saved(id.to_owned()));
        }
        fn failed_alone(&self, message: &str) {
            let _ = self
                .0
                .lock()
                .unwrap()
                .send(Event::FailedAlone(message.to_owned()));
        }
    }

    struct Setup {
        _dir: tempfile::TempDir,
        library: Library,
        summarizer: Summarizer,
        /// The title of each recording sent to the provider, which then waits for an answer.
        asked: Receiver<String>,
        answers: Sender<Result<Content, SummaryError>>,
        events: Receiver<Event>,
    }

    fn setup_with(key: Result<String, SummaryError>, is_connected: bool) -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::new(dir.path().join("recordings"));
        let (ask, asked) = channel();
        let (answers, answer) = channel();
        let (send, events) = channel();
        let (ask, answer) = (Mutex::new(ask), Mutex::new(answer));
        let backend = Backend {
            options: Box::new(move || {
                is_connected.then(|| Options {
                    provider: Provider::OpenAi,
                    model: "m-1".into(),
                })
            }),
            key: Box::new(move |_| key.clone()),
            summarize: Box::new(move |_, key, model, title, _| {
                assert_eq!((key, model), ("key", "m-1"));
                ask.lock().unwrap().send(title.to_owned()).unwrap();
                answer.lock().unwrap().recv().unwrap()
            }),
        };
        let observer = Arc::new(Observer(Mutex::new(send)));
        Setup {
            _dir: dir,
            summarizer: Summarizer::new(library.clone(), observer, backend),
            library,
            asked,
            answers,
            events,
        }
    }

    fn setup() -> Setup {
        setup_with(Ok("key".into()), true)
    }

    fn content(overview: &str) -> Content {
        Content {
            overview: overview.into(),
            sections: vec![],
        }
    }

    impl Setup {
        /// Of a day of December.
        fn add(&self, day: u32, title: &str, said: &[&str]) -> String {
            let now = Local.with_ymd_and_hms(2026, 12, day, 14, 30, 0).unwrap();
            let id = self
                .library
                .create(now, AudioFormat::Flac, title)
                .unwrap()
                .id;
            self.library
                .update(&id, |metadata| metadata.state = RecordingState::Ready)
                .unwrap();
            let lines = said
                .iter()
                .map(|text| Line {
                    kind: TrackKind::Microphone,
                    start: 0.0,
                    end: 1.0,
                    text: (*text).into(),
                })
                .collect();
            let transcript = Transcript {
                version: 1,
                model: "test".into(),
                lines,
            };
            self.library.save_transcript(&id, &transcript).unwrap();
            id
        }

        fn next_asked(&self) -> String {
            self.asked.recv_timeout(PATIENCE).unwrap()
        }

        fn next_event(&self) -> Event {
            self.events.recv_timeout(PATIENCE).unwrap()
        }

        fn wait_idle(&self) -> SummaryState {
            let start = Instant::now();
            loop {
                let state = self.summarizer.state();
                if state.active.is_none() && state.queued.is_empty() {
                    return state;
                }
                assert!(start.elapsed() < PATIENCE, "still busy");
                std::thread::sleep(Duration::from_millis(2));
            }
        }

        fn overview(&self, id: &str) -> Option<String> {
            Some(self.library.load_summary(id)?.content.overview)
        }
    }

    #[test]
    fn saves_the_summary_with_its_model() {
        let setup = setup();
        let id = setup.add(1, "A", &["Bom dia."]);

        setup.summarizer.request(&id, false);
        assert_eq!(setup.next_asked(), "A");
        assert_eq!(setup.summarizer.state().active, Some(id.clone()));
        setup.answers.send(Ok(content("Texto."))).unwrap();

        assert_eq!(setup.next_event(), Event::Saved(id.clone()));
        let summary = setup.library.load_summary(&id).unwrap();
        assert_eq!(summary.model, "m-1");
        assert_eq!(summary.content, content("Texto."));
        assert_eq!(setup.wait_idle(), SummaryState::default());
    }

    #[test]
    fn a_request_while_it_is_told_that_it_was_saved_is_not_another() {
        /// Asks again at the worst moment.
        struct Impatient(Mutex<Option<Arc<Summarizer>>>, Mutex<Sender<()>>);
        impl SummaryObserver for Impatient {
            fn state_changed(&self, _: &SummaryState) {}
            fn saved(&self, id: &str) {
                self.0.lock().unwrap().as_ref().unwrap().request(id, false);
                self.1.lock().unwrap().send(()).unwrap();
            }
            fn failed_alone(&self, _: &str) {}
        }
        let setup = setup();
        let id = setup.add(1, "A", &["Oi."]);
        let (send, saved) = channel();
        let observer = Arc::new(Impatient(Mutex::new(None), Mutex::new(send)));
        let backend = Backend {
            options: Box::new(|| {
                Some(Options {
                    provider: Provider::OpenAi,
                    model: "m-1".into(),
                })
            }),
            key: Box::new(|_| Ok("key".into())),
            summarize: Box::new(|_, _, _, _, _| Ok(content("a"))),
        };
        let summarizer = Arc::new(Summarizer::new(
            setup.library.clone(),
            observer.clone(),
            backend,
        ));
        *observer.0.lock().unwrap() = Some(summarizer.clone());

        summarizer.request(&id, false);

        saved.recv_timeout(PATIENCE).unwrap();
        assert!(saved.recv_timeout(Duration::from_millis(200)).is_err());
        assert_eq!(summarizer.state(), SummaryState::default());
    }

    #[test]
    fn two_requests_for_one_recording_are_one() {
        let setup = setup();
        let id = setup.add(1, "A", &["Bom dia."]);

        setup.summarizer.request(&id, true);
        setup.next_asked();
        setup.summarizer.request(&id, false);
        assert!(setup.summarizer.state().queued.is_empty());
        setup.answers.send(Ok(content("Texto."))).unwrap();

        setup.wait_idle();
        assert!(setup.asked.try_recv().is_err());
    }

    #[test]
    fn one_at_a_time() {
        let setup = setup();
        let first = setup.add(1, "A", &["Bom dia."]);
        let second = setup.add(2, "B", &["Bom dia."]);

        setup.summarizer.request(&first, false);
        setup.next_asked();
        setup.summarizer.request(&second, false);
        setup.summarizer.request(&second, false);

        assert_eq!(setup.summarizer.state().queued, [second.clone()]);
        assert!(setup.asked.try_recv().is_err());
        setup.answers.send(Ok(content("1"))).unwrap();
        assert_eq!(setup.next_asked(), "B");
        setup.answers.send(Ok(content("2"))).unwrap();
        setup.wait_idle();
        assert_eq!(setup.overview(&first).unwrap(), "1");
        assert_eq!(setup.overview(&second).unwrap(), "2");
    }

    #[test]
    fn a_cancelled_one_is_not_saved() {
        let setup = setup();
        let first = setup.add(1, "A", &["Bom dia."]);
        let second = setup.add(2, "B", &["Bom dia."]);
        let third = setup.add(3, "C", &["Bom dia."]);

        setup.summarizer.request(&first, false);
        setup.next_asked();
        setup.summarizer.request(&second, false);
        setup.summarizer.request(&third, false);
        setup.summarizer.cancel(&first);
        setup.summarizer.cancel(&second);

        let state = setup.summarizer.state();
        assert_eq!((state.active, state.queued), (None, vec![third.clone()]));
        setup.answers.send(Ok(content("1"))).unwrap();
        assert_eq!(setup.next_asked(), "C");
        setup.answers.send(Ok(content("3"))).unwrap();
        assert!(setup.wait_idle().errors.is_empty());
        assert_eq!(setup.overview(&first), None);
        assert_eq!(setup.overview(&second), None);
        assert_eq!(setup.overview(&third).unwrap(), "3");
    }

    /// Asks for a summary that fails, and gives what the interface shows.
    fn fail(setup: &Setup, id: &str, error: SummaryError) -> Failure {
        setup.summarizer.request(id, false);
        setup.next_asked();
        setup.answers.send(Err(error)).unwrap();
        setup.wait_idle().errors.remove(id).unwrap()
    }

    #[test]
    fn a_failure_keeps_the_old_summary() {
        let setup = setup();
        let id = setup.add(1, "A", &["Bom dia."]);
        setup.summarizer.request(&id, false);
        setup.next_asked();
        setup.answers.send(Ok(content("1"))).unwrap();
        setup.wait_idle();

        let failure = fail(&setup, &id, SummaryError::Offline);

        assert_eq!(failure.message, SummaryError::Offline.message(""));
        assert_eq!(setup.overview(&id).unwrap(), "1");
        setup.summarizer.request(&id, false);
        setup.next_asked();
        assert!(setup.summarizer.state().errors.is_empty());
        setup.answers.send(Ok(content("2"))).unwrap();
        setup.wait_idle();
    }

    #[test]
    fn a_deleted_recording_ends_quietly() {
        let setup = setup();
        let id = setup.add(1, "A", &["Bom dia."]);

        setup.summarizer.request(&id, true);
        setup.next_asked();
        setup.library.delete(&id).unwrap();
        setup.answers.send(Ok(content("1"))).unwrap();

        assert!(setup.wait_idle().errors.is_empty());
        assert!(!setup.library.root().join(&id).exists());
        assert!(setup.events.try_recv().is_err());
    }

    #[test]
    fn a_model_that_is_gone_asks_for_another() {
        let setup = setup();
        let id = setup.add(1, "A", &["Bom dia."]);

        for error in [SummaryError::ModelGone, SummaryError::ModelUnfit] {
            let failure = fail(&setup, &id, error);
            assert!(failure.needs_model);
            assert!(failure.message.contains("m-1"), "{}", failure.message);
        }
        assert!(!fail(&setup, &id, SummaryError::NoCredit).needs_model);
        assert!(setup.asked.try_recv().is_err());
    }

    #[test]
    fn nothing_said_is_not_sent() {
        let setup = setup();
        let id = setup.add(1, "A", &[]);

        setup.summarizer.request(&id, false);

        let failure = setup.wait_idle().errors.remove(&id).unwrap();
        assert_eq!(failure.message, SummaryError::NoSpeech.message(""));
        setup.summarizer.request(&id, true);
        assert!(setup.wait_idle().errors.is_empty());
        assert!(setup.asked.try_recv().is_err());
        assert!(setup.events.try_recv().is_err());
    }

    #[test]
    fn only_an_automatic_failure_warns_alone() {
        let setup = setup();
        let id = setup.add(1, "Pauta", &["Bom dia."]);
        fail(&setup, &id, SummaryError::ModelGone);
        assert!(setup.events.try_recv().is_err());

        setup.summarizer.request(&id, true);
        setup.next_asked();
        setup.answers.send(Err(SummaryError::ModelGone)).unwrap();

        let Event::FailedAlone(message) = setup.next_event() else {
            panic!("saved");
        };
        assert!(
            message.contains("Pauta") && message.contains("m-1"),
            "{message}"
        );
    }

    #[test]
    fn needs_a_provider() {
        let setup = setup_with(Ok("key".into()), false);
        let id = setup.add(1, "A", &["Bom dia."]);

        setup.summarizer.request(&id, false);

        let failure = setup.wait_idle().errors.remove(&id).unwrap();
        assert_eq!(failure.message, SummaryError::NotConnected.message(""));
    }

    #[test]
    fn a_locked_vault_is_not_a_missing_key() {
        let setup = setup_with(Err(SummaryError::Vault), true);
        let id = setup.add(1, "A", &["Bom dia."]);

        setup.summarizer.request(&id, false);

        let failure = setup.wait_idle().errors.remove(&id).unwrap();
        assert_eq!(failure.message, SummaryError::Vault.message(""));
        assert!(!failure.needs_model);
        assert!(setup.asked.try_recv().is_err());
    }
}
