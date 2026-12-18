//! Files of the model, downloaded once.

use std::{
    fmt,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    ops::Range,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::Duration,
};

use crate::i18n::{fill, tr};
use sha2::{Digest, Sha256};

pub const NAME: &str = "parakeet-tdt-0.6b-v3-int8";
/// Our own copy comes first. The other belongs to who converted the model, and may disappear.
const ORIGINS: [&str; 2] = [
    "https://github.com/Otarossoni/griska-models/releases/download/parakeet-tdt-0.6b-v3-int8",
    "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/42ca65b7119b95aaf6f38a96b16bae688da79edc",
];
pub const FILES: [ModelFile; 4] = [
    ModelFile {
        name: "encoder-model.int8.onnx",
        size: 636_386_400,
        sha256: "e8d4ad9e39f32d3fa75d7b688bd125fb9e4e471f84ef633254d8407982c80642",
    },
    ModelFile {
        name: "decoder_joint-model.int8.onnx",
        size: 30_045_854,
        sha256: "f47653b884df8e3ff8fb8153140398c2e3cbc76ef90d1265e2051041e6822c2c",
    },
    ModelFile {
        name: "nemo128.onnx",
        size: 139_764,
        sha256: "a9fde1486ebfcc08f328d75ad4610c67835fea58c73ba57e3209a6f6cf019e9f",
    },
    ModelFile {
        name: "vocab.txt",
        size: 93_939,
        sha256: "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d",
    },
];

/// Downloaded at a time. Between blocks, the download can stop.
const BLOCK: u64 = 4 * 1024 * 1024;
const BLOCK_TIMEOUT: Duration = Duration::from_secs(120);
/// Space that must be left on the disk.
const RESERVE: u64 = 500 * 1024 * 1024;

pub struct ModelFile {
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// Reads a range of bytes of a file of the model, given its name.
pub type Fetch<'a> = &'a dyn Fn(&str, Range<u64>) -> io::Result<Vec<u8>>;

#[derive(Debug)]
pub enum ModelError {
    NoSpace,
    Offline,
    Damaged,
    Cancelled,
    Io(io::Error),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoSpace => tr().model_no_space,
            Self::Offline => tr().model_offline,
            Self::Damaged => tr().model_damaged,
            Self::Cancelled => tr().transcription_cancelled,
            Self::Io(error) => {
                return f.write_str(&fill(tr().transcription_not_prepared, &[("error", error)]))
            }
        })
    }
}

impl From<io::Error> for ModelError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Files only get their final name after being verified, so names and sizes are enough.
pub fn is_ready(dir: &Path, files: &[ModelFile]) -> bool {
    files.iter().all(|file| is_present(dir, file))
}

fn is_present(dir: &Path, file: &ModelFile) -> bool {
    size(&dir.join(file.name)) == Some(file.size)
}

fn size(path: &Path) -> Option<u64> {
    fs::metadata(path).ok().map(|metadata| metadata.len())
}

fn partial_path(dir: &Path, file: &ModelFile) -> PathBuf {
    dir.join(format!("{}.part", file.name))
}

/// Downloads what is missing, from where it stopped. `progress` goes from 0 to 1.
pub fn ensure(
    dir: &Path,
    files: &[ModelFile],
    fetch: Fetch,
    free_space: &dyn Fn(&Path) -> io::Result<u64>,
    progress: &dyn Fn(f64),
    keep_going: &dyn Fn() -> bool,
) -> Result<(), ModelError> {
    if is_ready(dir, files) {
        return Ok(());
    }
    fs::create_dir_all(dir)?;

    let total: u64 = files.iter().map(|file| file.size).sum();
    let mut done: u64 = files
        .iter()
        .map(|file| {
            if is_present(dir, file) {
                file.size
            } else {
                size(&partial_path(dir, file)).unwrap_or(0).min(file.size)
            }
        })
        .sum();
    if free_space(dir)? < total - done + RESERVE {
        return Err(ModelError::NoSpace);
    }

    progress(done as f64 / total as f64);
    for file in files.iter().filter(|file| !is_present(dir, file)) {
        let path = partial_path(dir, file);
        let mut partial = OpenOptions::new().create(true).append(true).open(&path)?;
        let mut position = partial.metadata()?.len();

        while position < file.size {
            if !keep_going() {
                return Err(ModelError::Cancelled);
            }
            let range = position..file.size.min(position + BLOCK);
            let len = range.end - range.start;
            let block = fetch(file.name, range).map_err(|error| {
                eprintln!("Could not download {}: {error}", file.name);
                ModelError::Offline
            })?;
            if block.len() as u64 != len {
                eprintln!(
                    "Got {} bytes of {} instead of {len}",
                    block.len(),
                    file.name
                );
                return Err(ModelError::Offline);
            }
            partial.write_all(&block)?;
            position += len;
            done += len;
            progress(done as f64 / total as f64);
        }
        partial.sync_all()?;
        drop(partial);

        if digest(&path)? != file.sha256 {
            fs::remove_file(&path)?;
            return Err(ModelError::Damaged);
        }
        fs::rename(&path, dir.join(file.name))?;
    }
    Ok(())
}

/// Removes files whose content is wrong, so that they are downloaded again.
pub fn remove_damaged(dir: &Path, files: &[ModelFile]) -> io::Result<()> {
    for file in files {
        let path = dir.join(file.name);
        if path.exists() && digest(&path)? != file.sha256 {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

fn digest(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut block = vec![0; 1024 * 1024];
    loop {
        let len = file.read(&mut block)?;
        if len == 0 {
            return Ok(hex(&hasher.finalize()));
        }
        hasher.update(&block[..len]);
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .timeout_global(Some(BLOCK_TIMEOUT))
        .build()
        .into()
});

pub fn fetch(name: &str, range: Range<u64>) -> io::Result<Vec<u8>> {
    from_any(&ORIGINS, |origin| fetch_from(origin, name, range.clone()))
}

/// The answer of the first origin that works, or the last error.
fn from_any<T>(origins: &[&str], get: impl Fn(&str) -> io::Result<T>) -> io::Result<T> {
    let mut result = Err(io::Error::other("no origin"));
    for origin in origins {
        result = get(origin);
        match &result {
            Ok(_) => break,
            Err(error) => eprintln!("Could not download from {origin}: {error}"),
        }
    }
    result
}

fn fetch_from(origin: &str, name: &str, range: Range<u64>) -> io::Result<Vec<u8>> {
    let mut response = AGENT
        .get(format!("{origin}/{name}"))
        .header("Range", format!("bytes={}-{}", range.start, range.end - 1))
        .call()
        .map_err(io::Error::other)?;
    if response.status() != 206 {
        return Err(io::Error::other(format!("status {}", response.status())));
    }
    response
        .body_mut()
        .with_config()
        .limit(range.end - range.start + 1)
        .read_to_vec()
        .map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    const PLENTY: u64 = u64::MAX;

    fn content(seed: usize, len: usize) -> Vec<u8> {
        (0..len).map(|at| ((at * 31 + seed) % 251) as u8).collect()
    }

    /// Two files: one that takes two blocks and a small one.
    fn files() -> Vec<(ModelFile, Vec<u8>)> {
        [
            ("big", content(1, BLOCK as usize + 10)),
            ("small", content(2, 100)),
        ]
        .into_iter()
        .map(|(name, content)| {
            let sha256 = hex(&Sha256::digest(&content)).leak();
            let size = content.len() as u64;
            (ModelFile { name, size, sha256 }, content)
        })
        .collect()
    }

    #[test]
    fn partial_files_are_not_ready() {
        let dir = tempfile::tempdir().unwrap();
        let (files, contents): (Vec<_>, Vec<_>) = files().into_iter().unzip();

        fs::write(dir.path().join(files[0].name), &contents[0]).unwrap();
        assert!(!is_ready(dir.path(), &files));
        fs::write(partial_path(dir.path(), &files[1]), &contents[1]).unwrap();
        assert!(!is_ready(dir.path(), &files));
        fs::write(dir.path().join(files[1].name), &contents[1]).unwrap();
        assert!(is_ready(dir.path(), &files));
    }

    struct Setup {
        _temp: tempfile::TempDir,
        dir: PathBuf,
        files: Vec<ModelFile>,
        contents: Vec<Vec<u8>>,
        requests: Mutex<Vec<(String, Range<u64>)>>,
        progress: Mutex<Vec<f64>>,
    }

    impl Setup {
        fn new() -> Self {
            let temp = tempfile::tempdir().unwrap();
            let (files, contents) = files().into_iter().unzip();
            Self {
                dir: temp.path().join("models").join("model"),
                _temp: temp,
                files,
                contents,
                requests: Mutex::default(),
                progress: Mutex::default(),
            }
        }

        fn serve(&self, name: &str, range: Range<u64>) -> io::Result<Vec<u8>> {
            let mut requests = self.requests.lock().unwrap();
            requests.push((name.to_owned(), range.clone()));
            let index = self.files.iter().position(|file| file.name == name);
            let content = &self.contents[index.unwrap()];
            Ok(content[range.start as usize..range.end as usize].to_vec())
        }

        fn ensure(&self, fetch: Fetch, free: u64, keep_going: bool) -> Result<(), ModelError> {
            ensure(
                &self.dir,
                &self.files,
                fetch,
                &|_| Ok(free),
                &|progress| self.progress.lock().unwrap().push(progress),
                &|| keep_going,
            )
        }

        fn download(&self) -> Result<(), ModelError> {
            self.ensure(&|name, range| self.serve(name, range), PLENTY, true)
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(&self.dir)
                .into_iter()
                .flatten()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    #[test]
    fn downloads_and_verifies() {
        let setup = Setup::new();
        assert!(!is_ready(&setup.dir, &setup.files));

        setup.download().unwrap();

        assert!(is_ready(&setup.dir, &setup.files));
        assert_eq!(setup.names(), ["big", "small"]);
        assert_eq!(fs::read(setup.dir.join("big")).unwrap(), setup.contents[0]);
        let progress = setup.progress.lock().unwrap().clone();
        assert!(progress.is_sorted());
        assert_eq!(progress.last(), Some(&1.0));

        let requests = setup.requests.lock().unwrap().len();
        setup.download().unwrap();
        assert_eq!(setup.requests.lock().unwrap().len(), requests);
    }

    #[test]
    fn resumes_a_partial_file() {
        let setup = Setup::new();
        fs::create_dir_all(&setup.dir).unwrap();
        let partial = &setup.contents[0][..BLOCK as usize];
        fs::write(setup.dir.join("big.part"), partial).unwrap();

        setup.download().unwrap();

        let requests = setup.requests.lock().unwrap();
        assert_eq!(requests[0], ("big".to_owned(), BLOCK..BLOCK + 10));
        assert!(is_ready(&setup.dir, &setup.files));
    }

    #[test]
    fn refuses_wrong_content() {
        let setup = Setup::new();
        let wrong = |_: &str, range: Range<u64>| Ok(vec![0; (range.end - range.start) as usize]);

        let result = setup.ensure(&wrong, PLENTY, true);

        assert!(matches!(result, Err(ModelError::Damaged)));
        assert!(setup.names().is_empty());
    }

    #[test]
    fn refuses_a_block_of_the_wrong_size() {
        let setup = Setup::new();
        let result = setup.ensure(&|_, _| Ok(vec![0; 3]), PLENTY, true);
        assert!(matches!(result, Err(ModelError::Offline)));
    }

    #[test]
    fn offline_keeps_the_partial_file() {
        let setup = Setup::new();
        let drops = |name: &str, range: Range<u64>| match range.start {
            0 => setup.serve(name, range),
            _ => Err(io::ErrorKind::ConnectionReset.into()),
        };

        let result = setup.ensure(&drops, PLENTY, true);

        assert!(matches!(result, Err(ModelError::Offline)));
        assert_eq!(setup.names(), ["big.part"]);
        let len = fs::metadata(setup.dir.join("big.part")).unwrap().len();
        assert_eq!(len, BLOCK);
    }

    #[test]
    fn stops_when_asked() {
        let setup = Setup::new();
        let result = setup.ensure(&|name, range| setup.serve(name, range), PLENTY, false);
        assert!(matches!(result, Err(ModelError::Cancelled)));
        assert!(setup.requests.lock().unwrap().is_empty());
    }

    #[test]
    fn needs_free_space() {
        let setup = Setup::new();
        let result = setup.ensure(&|name, range| setup.serve(name, range), RESERVE, true);
        assert!(matches!(result, Err(ModelError::NoSpace)));
        assert!(setup.requests.lock().unwrap().is_empty());
    }

    #[test]
    fn removes_only_damaged_files() {
        let setup = Setup::new();
        setup.download().unwrap();
        fs::write(setup.dir.join("small"), [0; 100]).unwrap();
        assert!(is_ready(&setup.dir, &setup.files));

        remove_damaged(&setup.dir, &setup.files).unwrap();

        assert_eq!(setup.names(), ["big"]);
    }

    #[test]
    fn another_origin_replaces_one_that_fails() {
        let get = |origin: &str| match origin {
            "gone" => Err(io::Error::other("status 404")),
            origin => Ok(origin.to_owned()),
        };
        assert_eq!(from_any(&["first", "second"], get).unwrap(), "first");
        assert_eq!(from_any(&["gone", "second"], get).unwrap(), "second");
        let error = from_any(&["gone", "gone"], get).unwrap_err();
        assert_eq!(error.to_string(), "status 404");
    }

    /// Each origin must have every file: `fetch` would hide that one is gone.
    #[test]
    #[ignore = "uses the network"]
    fn fetches_from_the_real_origins() {
        for origin in ORIGINS {
            let vocab = &FILES[3];
            let content = fetch_from(origin, vocab.name, 0..vocab.size).unwrap();
            assert_eq!(hex(&Sha256::digest(&content)), vocab.sha256);
            for file in &FILES {
                let (name, size) = (file.name, file.size);
                // The last byte also proves the size.
                assert_eq!(fetch_from(origin, name, size - 1..size).unwrap().len(), 1);
                assert!(fetch_from(origin, name, size..size + 1).is_err(), "{name}");
            }
        }
    }

    #[test]
    #[ignore = "downloads 670 MB"]
    fn downloads_the_real_model() {
        let dir = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR").to_owned() + "/target").unwrap();
        ensure(
            dir.path(),
            &FILES,
            &|name, range| fetch_from(ORIGINS[0], name, range),
            &|_| Ok(u64::MAX),
            &|_| {},
            &|| true,
        )
        .unwrap();
        assert!(is_ready(dir.path(), &FILES));
    }
}
