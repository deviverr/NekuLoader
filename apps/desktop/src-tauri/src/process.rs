//! Launching and stopping helper programs (yt-dlp, FFmpeg, Deno, SpotDL).
//!
//! Every helper goes through here so that on Windows none of them opens a
//! console window, and none of them outlives the app.

#[cfg(unix)]
use std::io;
#[cfg(windows)]
use std::{env, path::PathBuf};
use std::{
    process::{Output, Stdio},
    time::Duration,
};

#[cfg(unix)]
use tokio::time::{Instant, sleep};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader},
    process::{Child, Command},
    sync::mpsc,
    time::timeout,
};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Settings shared by every helper process. Call before spawning.
pub fn prepare(command: &mut Command) {
    // This protects against early returns after spawning. Explicit cancellation
    // still uses `terminate_tree` so descendants are stopped as well.
    command.kill_on_drop(true);
    // yt-dlp and SpotDL are Python programs. Without this they write piped
    // output in the system code page (cp1251 on Russian Windows).
    command
        .env("PYTHONUTF8", "1")
        .env("PYTHONIOENCODING", "utf-8");

    #[cfg(unix)]
    command.process_group(0);
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
}

/// Spawns a prepared command and ties the child to the app's lifetime.
pub fn spawn(command: &mut Command) -> std::io::Result<Child> {
    prepare(command);
    let child = command.spawn()?;
    #[cfg(windows)]
    adopt(&child);
    Ok(child)
}

/// Adds the child to a job object that Windows closes together with the app,
/// so a crash or End Task cannot leave a downloader writing into the music
/// folder. Processes the child starts afterwards join the same job.
#[cfg(windows)]
fn adopt(child: &Child) {
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };

    static JOB: OnceLock<Option<usize>> = OnceLock::new();
    let job = JOB.get_or_init(|| {
        // SAFETY: plain Win32 calls with a zero-initialised, correctly sized
        // structure. The handle is kept open on purpose until the app exits.
        unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return None;
            }
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let applied = SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&limits).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            );
            (applied != 0).then_some(job as usize)
        }
    });
    if let (Some(job), Some(handle)) = (job, child.raw_handle()) {
        // SAFETY: both handles are valid; `child` is borrowed for the call.
        if unsafe { AssignProcessToJobObject(*job as _, handle as _) } == 0 {
            log::warn!("A helper process could not be tied to the app's lifetime");
        }
    }
}

pub enum RunError {
    Start(std::io::Error),
    TimedOut,
}

/// Runs a short command to completion. Unlike `Command::output` with a plain
/// timeout, a program that hangs is stopped together with its descendants;
/// the one-file yt-dlp and SpotDL builds always run as two processes.
pub async fn output(command: &mut Command, limit: Duration) -> Result<Output, RunError> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = spawn(command).map_err(RunError::Start)?;
    let stdout = tokio::spawn(read_all(child.stdout.take()));
    let stderr = tokio::spawn(read_all(child.stderr.take()));
    match timeout(limit, child.wait()).await {
        Ok(Ok(status)) => Ok(Output {
            status,
            stdout: stdout.await.unwrap_or_default(),
            stderr: stderr.await.unwrap_or_default(),
        }),
        Ok(Err(error)) => Err(RunError::Start(error)),
        Err(_) => {
            terminate_tree(&mut child).await;
            Err(RunError::TimedOut)
        }
    }
}

const MAX_SHORT_OUTPUT: u64 = 1024 * 1024;

async fn read_all<R: AsyncRead + Unpin>(reader: Option<R>) -> Vec<u8> {
    let mut bytes = Vec::new();
    if let Some(mut reader) = reader {
        let _ = (&mut reader)
            .take(MAX_SHORT_OUTPUT)
            .read_to_end(&mut bytes)
            .await;
        // Keep draining so a chatty program cannot block on a full pipe.
        let _ = tokio::io::copy(&mut reader, &mut tokio::io::sink()).await;
    }
    bytes
}

/// Sends each output line to `sender`. Bytes that are not UTF-8 are replaced
/// rather than treated as an error: stopping here would close the pipe under
/// the running program and fail the download.
pub async fn forward_lines<R>(reader: R, is_stderr: bool, sender: mpsc::Sender<(bool, String)>)
where
    R: AsyncRead + Unpin,
{
    let mut reader = BufReader::new(reader);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&line).trim_end().to_string();
                if sender.send((is_stderr, text)).await.is_err() {
                    break;
                }
            }
        }
    }
}

pub async fn terminate_tree(child: &mut Child) {
    #[cfg(unix)]
    {
        if let Some(pid) = child.id()
            && signal_process_group(pid, SIGTERM).is_ok()
        {
            let deadline = Instant::now() + Duration::from_millis(1_500);
            loop {
                // Reap the direct child as soon as possible while checking
                // whether any descendant remains in its process group.
                let _ = child.try_wait();
                if !process_group_exists(pid) {
                    let _ = child.wait().await;
                    return;
                }
                if Instant::now() >= deadline {
                    break;
                }
                sleep(Duration::from_millis(50)).await;
            }

            let _ = signal_process_group(pid, SIGKILL);
            let _ = child.wait().await;
            return;
        }
    }

    #[cfg(windows)]
    {
        let mut taskkill_succeeded = false;
        if let Some(pid) = child.id() {
            let mut taskkill = Command::new(system32().join("taskkill.exe"));
            taskkill
                .args(["/PID", &pid.to_string(), "/T", "/F"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW);
            taskkill_succeeded = taskkill.status().await.is_ok_and(|status| status.success());
        }
        if taskkill_succeeded && timeout(Duration::from_secs(5), child.wait()).await.is_ok() {
            return;
        }
    }

    // Fallback for an already-exited process, a failed process-group signal,
    // or a platform without process-tree primitives.
    let _ = child.start_kill();
    let _ = child.wait().await;
}

#[cfg(windows)]
pub fn system32() -> PathBuf {
    env::var_os("SystemRoot")
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("System32")
}

#[cfg(unix)]
const SIGKILL: i32 = 9;
#[cfg(unix)]
const SIGTERM: i32 = 15;

#[cfg(unix)]
unsafe extern "C" {
    #[link_name = "kill"]
    fn posix_kill(pid: i32, signal: i32) -> i32;
}

#[cfg(unix)]
fn send_unix_signal(pid: i32, signal: i32) -> io::Result<()> {
    // SAFETY: POSIX `kill` only observes the integer pid/signal values. No
    // pointers or borrowed memory cross the FFI boundary.
    if unsafe { posix_kill(pid, signal) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(unix)]
fn signal_process_group(pid: u32, signal: i32) -> io::Result<()> {
    let process_group = i32::try_from(pid)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "process id is out of range"))?;
    send_unix_signal(-process_group, signal)
}

#[cfg(unix)]
fn process_group_exists(pid: u32) -> bool {
    signal_process_group(pid, 0).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Кино" in cp1251, the way a Python tool writes it on Russian Windows.
    #[tokio::test]
    async fn output_that_is_not_utf8_does_not_end_the_stream() {
        let raw: &[u8] = b"[download] Destination: \xca\xe8\xed\xee.webm\r\nneku-progress|50%|1|2\r\nlast";
        let (sender, mut receiver) = mpsc::channel(8);
        forward_lines(raw, false, sender).await;
        let mut lines = Vec::new();
        while let Some((_, line)) = receiver.recv().await {
            lines.push(line);
        }
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("[download] Destination: "));
        assert_eq!(lines[1], "neku-progress|50%|1|2");
        assert_eq!(lines[2], "last");
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn a_hung_program_is_stopped_with_its_descendants() {
        let marker = format!("neku-{}", uuid::Uuid::new_v4().simple());
        let mut command = Command::new(system32().join("cmd.exe"));
        // cmd starts ping, so there is a grandchild to clean up.
        command.args(["/d", "/c", &format!("title {marker} & ping -n 60 127.0.0.1")]);
        let started = std::time::Instant::now();
        let result = output(&mut command, Duration::from_millis(1_500)).await;
        assert!(matches!(result, Err(RunError::TimedOut)));
        // Were ping still alive it would hold the pipes for a minute.
        assert!(started.elapsed() < Duration::from_secs(15));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn cancellation_terminates_the_windows_process_tree() {
        let mut command = Command::new(system32().join("cmd.exe"));
        command
            .args(["/d", "/c", "ping -n 60 127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = spawn(&mut command).unwrap();
        let mut stdout = child.stdout.take().unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        terminate_tree(&mut child).await;
        // The pipe reaches its end only once every process holding it is gone.
        let mut rest = Vec::new();
        timeout(Duration::from_secs(5), stdout.read_to_end(&mut rest))
            .await
            .expect("a descendant survived cancellation")
            .unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn cancellation_terminates_the_descendant_process_group() {
        let mut command = Command::new("/bin/sh");
        command
            .args(["-c", "sleep 30 & echo $!; wait"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        let mut child = spawn(&mut command).expect("spawn process tree fixture");
        let child_pid = child.id().expect("fixture child pid");
        let stdout = child.stdout.take().expect("fixture stdout");
        let mut lines = BufReader::new(stdout).lines();
        let descendant_pid: i32 = timeout(Duration::from_secs(2), lines.next_line())
            .await
            .expect("fixture printed descendant pid")
            .expect("read descendant pid")
            .expect("descendant pid line")
            .trim()
            .parse()
            .expect("numeric descendant pid");

        assert_ne!(descendant_pid, child_pid as i32);
        assert!(unix_process_exists(descendant_pid));

        terminate_tree(&mut child).await;

        for _ in 0..20 {
            if !unix_process_exists(descendant_pid) {
                return;
            }
            sleep(Duration::from_millis(25)).await;
        }
        assert!(
            !unix_process_exists(descendant_pid),
            "descendant process {descendant_pid} survived cancellation"
        );
    }

    #[cfg(unix)]
    fn unix_process_exists(pid: i32) -> bool {
        match send_unix_signal(pid, 0) {
            Ok(()) => true,
            // ESRCH is 3 on the Unix targets supported by Tauri (macOS and
            // Linux). Other failures, such as EPERM, still mean it exists.
            Err(error) => error.raw_os_error() != Some(3),
        }
    }
}
