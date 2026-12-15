//! The trainer's one log file, `ghst-trainer.log` beside the DLL: what was found in the title, what is
//! missing, what was done. Started anew on every run; nothing is written before [`init`].

use std::collections::VecDeque;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

struct Log {
    path: PathBuf,
    start: Instant,
}

static LOG: OnceLock<Log> = OnceLock::new();
/// Lines are written whole, one thread at a time.
static WRITE: Mutex<()> = Mutex::new(());

/// The log's name, beside the DLL.
pub const FILE_NAME: &str = "ghst-trainer.log";
/// v0.5.8: the breadcrumb file beside the log: the last [TRACE_KEEP] risky steps, rewritten before each one, so a
/// freeze or crash leaves the step it stopped in as its last line. The next run copies it into the log.
pub const TRACE_NAME: &str = "ghst-trainer-trace.txt";
/// How many steps the breadcrumb file keeps.
const TRACE_KEEP: usize = 24;
/// How often a breadcrumb is also written to the log itself.
const TRACE_TO_LOG_EVERY: Duration = Duration::from_secs(5);

struct Trace {
    steps: VecDeque<String>,
    last_to_log: Option<Instant>,
}

static TRACE: Mutex<Trace> = Mutex::new(Trace {
    steps: VecDeque::new(),
    last_to_log: None,
});

/// Starts the log at `path` (once; a later call changes nothing), emptying what an earlier run left.
pub fn init(path: &Path) {
    if LOG
        .set(Log {
            path: path.to_owned(),
            start: Instant::now(),
        })
        .is_ok()
    {
        let _ = std::fs::write(path, b"");
        // The last run's breadcrumbs, if it left any: where it was when it ended (a freeze or crash stops in its
        // last step; a clean exit's last step simply finished).
        let trace = path.with_file_name(TRACE_NAME);
        if let Ok(old) = std::fs::read_to_string(&trace) {
            let steps: Vec<&str> = old.lines().filter(|l| !l.trim().is_empty()).collect();
            if !steps.is_empty() {
                line(&format!(
                    "crash-trace: the last run's final {} steps (from {TRACE_NAME}; if it froze or crashed, the last one is where):",
                    steps.len()
                ));
                for step in steps {
                    line(&format!("crash-trace: last run: {step}"));
                }
            }
        }
        let _ = std::fs::write(&trace, b"");
    }
}

/// v0.5.8: a breadcrumb before a risky step (a sweep's deletes, a repair): written to [TRACE_NAME] at once (the file
/// is rewritten whole, so nothing waits in a buffer), and to the log at most every [TRACE_TO_LOG_EVERY].
pub fn breadcrumb(step: &str) {
    let Some(log) = LOG.get() else { return };
    let now = Instant::now();
    let stamped_step = stamped(log.start.elapsed().as_secs_f64(), step);
    let to_log = {
        let mut t = TRACE.lock().unwrap_or_else(|e| e.into_inner());
        push_step(&mut t.steps, stamped_step);
        let text = t.steps.iter().fold(String::new(), |mut s, l| {
            s.push_str(l);
            s.push('\n');
            s
        });
        let _ = std::fs::write(log.path.with_file_name(TRACE_NAME), text);
        let due = t
            .last_to_log
            .is_none_or(|at| now.saturating_duration_since(at) >= TRACE_TO_LOG_EVERY);
        if due {
            t.last_to_log = Some(now);
        }
        due
    };
    if to_log {
        line(&format!("crash-trace: {step}"));
    }
}

fn push_step(steps: &mut VecDeque<String>, step: String) {
    if steps.len() >= TRACE_KEEP {
        steps.pop_front();
    }
    steps.push_back(step);
}

/// The log file, once [`init`] ran.
pub fn path() -> Option<&'static Path> {
    LOG.get().map(|log| log.path.as_path())
}

/// One line, with the seconds since [`init`].
pub fn line(text: &str) {
    let Some(log) = LOG.get() else { return };
    let _one = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log.path)
    {
        let _ = writeln!(file, "{}", stamped(log.start.elapsed().as_secs_f64(), text));
    }
}

fn stamped(seconds: f64, text: &str) -> String {
    format!("[{seconds:9.3}] {text}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_go_to_the_file_with_the_time_since_the_start() {
        assert_eq!(stamped(1.5, "hello"), "[    1.500] hello");
        let dir =
            std::env::temp_dir().join(format!("ghst-trainer-log-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(FILE_NAME);
        std::fs::write(&file, "an earlier run\n").unwrap();
        init(&file);
        line("one");
        line("two");
        let text = std::fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{text}");
        assert!(lines[0].ends_with("] one") && lines[1].ends_with("] two"));
        assert_eq!(path(), Some(file.as_path()));
        // v0.5.8 breadcrumbs: the trace file holds the latest step at once; the log gets it too (first one).
        breadcrumb("sweep: removing 3 vehicles");
        let trace = std::fs::read_to_string(dir.join(TRACE_NAME)).unwrap();
        assert!(
            trace.trim_end().ends_with("] sweep: removing 3 vehicles"),
            "{trace}"
        );
        breadcrumb("sweep: done");
        let trace = std::fs::read_to_string(dir.join(TRACE_NAME)).unwrap();
        assert!(
            trace.trim_end().ends_with("] sweep: done") && trace.lines().count() == 2,
            "{trace}"
        );
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            text.contains("crash-trace: sweep: removing 3 vehicles"),
            "{text}"
        );
        assert!(
            !text.contains("crash-trace: sweep: done"),
            "rate limited in the log: {text}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_breadcrumb_file_keeps_the_last_steps_only() {
        let mut steps = VecDeque::new();
        for i in 0..(TRACE_KEEP + 5) {
            push_step(&mut steps, format!("step {i}"));
        }
        assert_eq!(steps.len(), TRACE_KEEP);
        assert_eq!(
            steps.back().map(String::as_str),
            Some(format!("step {}", TRACE_KEEP + 4).as_str())
        );
        assert_eq!(steps.front().map(String::as_str), Some("step 5"));
    }
}
