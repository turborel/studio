//! Activity (RULES.md D76): a server's activity read each second on a
//! monitoring connection of its own, opened beside the user's, and kept by
//! a flight recorder in memory: the timeline of statements, sessions,
//! waits and the server's counts, and the sessions and statements behind
//! each second, so the user can pause and go back to an incident. A
//! recording is saved to a file, and opened again, only as the user asks.

pub mod alerts;
pub mod blocking;
pub mod clock;
pub mod heat;
pub mod probes;
pub mod progress;
pub mod recorder;

use std::collections::{BTreeMap, HashMap};
use std::io::Read as _;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};

use crate::connections::manager::ConnectionManager;
use crate::error::{Result, StudioError};
use crate::events::ConnectionId;
use crate::store::FORMAT;
use alerts::Alert;
use blocking::Blocker;
use heat::Heat;
use probes::{MONITOR_APPLICATION, Sources};
use recorder::{Detail, Point, Recorder};

/// The most bytes of a recording's file read back: its seconds and its
/// texts, each text once, as `recorder::MAX_BYTES` keeps them, written as
/// JSON, four times over.
pub const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;

/// A connection's recording: its monitoring connection, what it may read,
/// and its seconds.
struct Recording {
    monitor: ConnectionId,
    sources: Sources,
    recorder: Recorder,
}

/// Which recording a request reads: a connection's, or the one opened of a
/// file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Source {
    /// The recording of the user's connection `connection`.
    Connection {
        /// The user's connection.
        connection: ConnectionId,
    },
    /// The recording opened of a file.
    File,
}

/// What a recording is, as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingView {
    /// Its name: the connection's, or the file's.
    pub name: String,
    /// What its server let it read.
    pub sources: Sources,
    /// Its points, the oldest first.
    pub points: Vec<Point>,
}

/// A second as the window shows it: its sessions and statements, and who
/// blocks whom among its sessions (D77), drawn as it is asked for, so a
/// recording keeps nothing more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Second {
    /// Its sessions and statements.
    #[serde(flatten)]
    pub detail: Detail<String>,
    /// Each session holding a lock another waits on, the sessions waiting
    /// on it beneath.
    pub blocking: Vec<Blocker>,
}

impl Second {
    /// The second of `detail`.
    fn of(detail: Detail<String>) -> Second {
        Second { blocking: blocking::tree(&detail.sessions), detail }
    }
}

/// A recording as its file holds it (R-FMT-1): each text once, named by its
/// number.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RecordingFile {
    format: u32,
    name: String,
    sources: Sources,
    texts: Vec<String>,
    seconds: Vec<(Point, Detail<u32>)>,
    heat: Vec<Heat>,
}

/// Every recording: each connection's, and one opened of a file.
#[derive(Default)]
pub struct Activity {
    recordings: Mutex<BTreeMap<ConnectionId, Arc<Mutex<Recording>>>>,
    opened: Mutex<Option<(String, Sources, Recorder)>>,
}

/// `lock` held, whatever a panic left.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The failure of a recording not begun.
fn not_recording(connection: ConnectionId) -> StudioError {
    StudioError::misuse(format!("[DESIGN] connection {connection}'s activity is not being recorded"))
}

impl Activity {
    /// No recording.
    pub fn new() -> Activity {
        Activity::default()
    }

    /// Connection `connection`'s recording.
    fn recording(&self, connection: ConnectionId) -> Result<Arc<Mutex<Recording>>> {
        held(&self.recordings).get(&connection).cloned().ok_or_else(|| not_recording(connection))
    }

    /// Begins recording connection `connection`'s activity, on a monitoring
    /// connection opened beside it; of one recorded already, goes on.
    /// Gives what its server lets it read.
    ///
    /// # Errors
    ///
    /// The connection's, as the monitoring connection is opened; the
    /// server's, as what it may read is found.
    pub fn start(&self, manager: &ConnectionManager, connection: ConnectionId) -> Result<Sources> {
        if let Ok(recording) = self.recording(connection) {
            return Ok(held(&recording).sources);
        }
        // A session the standing says is neither the owner's nor a holder of MONITOR reads no SERVER, which it
        // would see no rows of; one whose standing was not read is read as before, the server deciding (RULES.md D82).
        let owner = manager.session(connection)?.standing.is_none_or(|s| s.owner || s.monitor);
        let monitor = manager.open_beside(connection, Some(MONITOR_APPLICATION))?.connection;
        let begun = probes::sources(manager, monitor, owner).and_then(|sources| Ok((sources, probes::baseline(manager, monitor)?)));
        let (sources, baseline) = match begun {
            Ok(begun) => begun,
            Err(e) => {
                let _ = manager.close(monitor); // Its failure is the one told.
                return Err(e);
            }
        };
        let mut recorder = Recorder::new();
        recorder.baseline(baseline);
        let recording = Recording { monitor, sources, recorder };
        held(&self.recordings).insert(connection, Arc::new(Mutex::new(recording)));
        Ok(sources)
    }

    /// Reads connection `connection`'s second at `at`, by Studio's clock,
    /// keeps it, and gives its point. A monitoring connection lost is
    /// connected again for the next second.
    ///
    /// # Errors
    ///
    /// SQLCODE -910 of a connection not recorded; the server's.
    pub fn sample(&self, manager: &ConnectionManager, connection: ConnectionId, at: u64) -> Result<Point> {
        let recording = self.recording(connection)?;
        let mut recording = held(&recording);
        let since = recording.recorder.since().map(str::to_owned);
        let (monitor, sources) = (recording.monitor, recording.sources);
        // The hot indexes are read each `heat::HEAT_MS`, not each second
        // (RULES.md D78).
        let due = (sources.indexes || sources.tables) && recording.recorder.heat().due(at);
        let read = probes::read(manager, monitor, sources, since.as_deref())
            .and_then(|read| Ok((read, if due { Some(heat::counted(manager, monitor, sources)?) } else { None })));
        match read {
            Ok((read, counted)) => {
                if let Some(counted) = counted {
                    recording.recorder.heat_mut().record(at, counted);
                }
                Ok(recording.recorder.record(at, read))
            }
            Err(e) => {
                if e.ends_connection() {
                    let _ = manager.reconnect(recording.monitor); // Tried again at the next second, whatever it gives.
                }
                Err(e)
            }
        }
    }

    /// Ends connection `connection`'s recording, its monitoring connection
    /// closed and its seconds let go; of one not recorded, nothing.
    pub fn stop(&self, manager: &ConnectionManager, connection: ConnectionId) {
        let removed = held(&self.recordings).remove(&connection);
        if let Some(recording) = removed {
            let _ = manager.close(held(&recording).monitor); // One closed already is let go all the same.
        }
    }

    /// Whether connection `connection`'s activity is recorded.
    pub fn recorded(&self, connection: ConnectionId) -> bool {
        held(&self.recordings).contains_key(&connection)
    }

    /// The recording `source` names: its name and sources, and its points.
    ///
    /// # Errors
    ///
    /// SQLCODE -910 of a connection not recorded, or no file opened.
    pub fn view(&self, source: Source, name: &str) -> Result<RecordingView> {
        match source {
            Source::Connection { connection } => {
                let recording = self.recording(connection)?;
                let recording = held(&recording);
                Ok(RecordingView { name: name.to_owned(), sources: recording.sources, points: recording.recorder.points() })
            }
            Source::File => {
                let opened = held(&self.opened);
                let (name, sources, recorder) = opened.as_ref().ok_or_else(|| StudioError::misuse("[DESIGN] no recording is opened"))?;
                Ok(RecordingView { name: name.clone(), sources: *sources, points: recorder.points() })
            }
        }
    }

    /// The sessions and statements behind the second at `at` of `source`,
    /// or the latest before it, and who blocks whom among them.
    ///
    /// # Errors
    ///
    /// SQLCODE -910 of a connection not recorded, or no file opened.
    pub fn detail(&self, source: Source, at: u64) -> Result<Option<Second>> {
        let detail = match source {
            Source::Connection { connection } => {
                let recording = self.recording(connection)?;
                held(&recording).recorder.detail(at)
            }
            Source::File => {
                let opened = held(&self.opened);
                opened.as_ref().ok_or_else(|| StudioError::misuse("[DESIGN] no recording is opened"))?.2.detail(at)
            }
        };
        Ok(detail.map(Second::of))
    }

    /// `of` the recorder `source` names.
    fn of_recorder<R>(&self, source: Source, of: impl FnOnce(&Recorder) -> R) -> Result<R> {
        match source {
            Source::Connection { connection } => {
                let recording = self.recording(connection)?;
                let found = of(&held(&recording).recorder);
                Ok(found)
            }
            Source::File => {
                let opened = held(&self.opened);
                Ok(of(&opened.as_ref().ok_or_else(|| StudioError::misuse("[DESIGN] no recording is opened"))?.2))
            }
        }
    }

    /// The hot indexes and tables of `source` read at `at`, or the latest
    /// reading before it (RULES.md D78).
    ///
    /// # Errors
    ///
    /// SQLCODE -910 of a connection not recorded, or no file opened.
    pub fn heat(&self, source: Source, at: u64) -> Result<Option<Heat>> {
        self.of_recorder(source, |r| r.heat().at(at))
    }

    /// The statements of `source` that got slower over the minutes up to
    /// `at` (RULES.md D78).
    ///
    /// # Errors
    ///
    /// SQLCODE -910 of a connection not recorded, or no file opened.
    pub fn alerts(&self, source: Source, at: u64) -> Result<Vec<Alert>> {
        self.of_recorder(source, |r| alerts::alerts(r.seconds().map(|(_, d)| d), at))
    }

    /// Writes connection `connection`'s recording, named `name`, to `path`,
    /// its owner's alone (R-SEC-2).
    ///
    /// # Errors
    ///
    /// SQLCODE -910 of a connection not recorded, or a file not written.
    pub fn save(&self, connection: ConnectionId, name: &str, path: &Path) -> Result<()> {
        let recording = self.recording(connection)?;
        let file = {
            let recording = held(&recording);
            let mut numbers: HashMap<Arc<str>, u32> = HashMap::new();
            let mut texts = Vec::new();
            let mut number = |t: &Arc<str>| {
                *numbers.entry(Arc::clone(t)).or_insert_with(|| {
                    texts.push(t.to_string());
                    u32::try_from(texts.len().saturating_sub(1)).unwrap_or(u32::MAX)
                })
            };
            let seconds = recording.recorder.seconds().map(|(p, d)| (p.clone(), d.texts(&mut number))).collect();
            let heat = recording.recorder.heat().all().cloned().collect();
            RecordingFile { format: FORMAT, name: name.to_owned(), sources: recording.sources, texts, seconds, heat }
        };
        crate::store::write(path, &file)
    }

    /// Opens the recording of the file `path`, in place of one opened
    /// before, and gives it.
    ///
    /// # Errors
    ///
    /// SQLCODE -910 of a file that cannot be read, longer than
    /// `MAX_FILE_BYTES`, not a recording, of another format, or naming a
    /// text it has not.
    pub fn open(&self, path: &Path) -> Result<RecordingView> {
        let refused = |why: String| StudioError::misuse(format!("[DESIGN] {} is not a recording Studio reads: {why}", path.display()));
        let file = std::fs::File::open(path).map_err(|e| refused(e.to_string()))?;
        let mut bytes = Vec::new();
        file.take(MAX_FILE_BYTES.saturating_add(1)).read_to_end(&mut bytes).map_err(|e| refused(e.to_string()))?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_FILE_BYTES {
            return Err(refused(format!("it is longer than {MAX_FILE_BYTES} bytes")));
        }
        let file: RecordingFile = serde_json::from_slice(&bytes).map_err(|e| refused(e.to_string()))?;
        if file.format != FORMAT {
            return Err(refused(format!("it is of format {}, where Studio reads format {FORMAT} alone", file.format)));
        }
        let recorder = Recorder::of(&file.texts, file.seconds).map_err(refused)?.with_heat(file.heat);
        let view = RecordingView { name: file.name.clone(), sources: file.sources, points: recorder.points() };
        *held(&self.opened) = Some((file.name, file.sources, recorder));
        Ok(view)
    }
}

#[cfg(test)]
impl Activity {
    /// Keeps `recorder` as connection `connection`'s recording, of no
    /// monitoring connection, for the tests of the recorder's files.
    pub(crate) fn insert_for_tests(&self, connection: ConnectionId, recorder: Recorder) {
        let recording = Recording { monitor: 0, sources: Sources::default(), recorder };
        held(&self.recordings).insert(connection, Arc::new(Mutex::new(recording)));
    }
}

#[cfg(test)]
mod tests;
