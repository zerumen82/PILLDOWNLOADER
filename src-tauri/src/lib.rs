use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter};

#[derive(Serialize)]
struct PreviewInfo {
    title: String,
    thumbnail: String,
    playlist: bool,
    playlist_count: Option<u64>,
}

#[derive(Serialize)]
struct DownloadOutcome {
    files: Vec<String>,
    failed: usize,
    failed_ids: Vec<String>,
}

struct RunOutcome {
    files: Vec<String>,
    errors: Vec<String>,
    failed_ids: Vec<String>,
    cancelled: bool,
    success: bool,
    exit_code: Option<i32>,
    last_stderr: String,
    last_warning: Option<String>,
    stderr_tail: Vec<String>,
}

/// Console processes (`python`, `yt-dlp`, `taskkill`) must not pop their own
/// windows when the app runs detached from a terminal (release build).
fn base_command(program: &str) -> std::process::Command {
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn async_command(program: &str) -> tokio::process::Command {
    tokio::process::Command::from(base_command(program))
}

/// yt-dlp on Windows prints paths in the ANSI code page (e.g. `á` as the single
/// byte `0xE1`), which is not valid UTF-8. Decoding those bytes as lossy UTF-8
/// would corrupt the path; Windows-1252 maps them back to the real characters.
fn decode_output(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => bytes.iter().map(|b| cp1252_char(*b)).collect(),
    }
}

fn cp1252_char(byte: u8) -> char {
    match byte {
        0x80 => '\u{20AC}',
        0x82 => '\u{201A}',
        0x83 => '\u{0192}',
        0x84 => '\u{201E}',
        0x85 => '\u{2026}',
        0x86 => '\u{2020}',
        0x87 => '\u{2021}',
        0x88 => '\u{02C6}',
        0x89 => '\u{2030}',
        0x8A => '\u{0160}',
        0x8B => '\u{2039}',
        0x8C => '\u{0152}',
        0x8E => '\u{017D}',
        0x91 => '\u{2018}',
        0x92 => '\u{2019}',
        0x93 => '\u{201C}',
        0x94 => '\u{201D}',
        0x95 => '\u{2022}',
        0x96 => '\u{2013}',
        0x97 => '\u{2014}',
        0x98 => '\u{02DC}',
        0x99 => '\u{2122}',
        0x9A => '\u{0161}',
        0x9B => '\u{203A}',
        0x9C => '\u{0153}',
        0x9E => '\u{017E}',
        0x9F => '\u{0178}',
        other => other as char,
    }
}

/// Progress across a whole run: `done` finished items plus the percentage of
/// the file being downloaded, over the number of items expected.
fn overall_progress(done: usize, file_pct: f64, total_items: Option<u64>) -> f64 {
    match total_items {
        Some(total) if total > 0 => {
            let value = (done as f64 + (file_pct / 100.0)) / total as f64 * 100.0;
            value.clamp(0.0, 100.0)
        }
        _ => file_pct.clamp(0.0, 100.0),
    }
}

/// Run one yt-dlp pass, streaming progress/logs to the UI.
async fn run_ytdlp<R: tauri::Runtime>(
    app: &AppHandle<R>,
    control: &DownloadControl,
    program: &str,
    args: &[String],
    done_base: usize,
    total_items: Option<u64>,
) -> Result<RunOutcome, String> {
    let mut child = async_command(program)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("descarga fallo al lanzar: {}", e))?;

    if let Ok(mut slot) = control.pid.lock() {
        *slot = child.id();
    }

    let stdout = child.stdout.take().ok_or("sin stdout")?;
    let stderr = child.stderr.take().ok_or("sin stderr")?;

    use tokio::io::AsyncBufReadExt;
    // Read raw bytes and decode lossily: a title with unencodable characters can
    // make a line invalid UTF-8, and `lines()` would then stop reading and drop
    // the printed file paths (looks like "nothing was downloaded").
    let mut stdout_reader = tokio::io::BufReader::new(stdout);
    let mut stderr_reader = tokio::io::BufReader::new(stderr);

    // Finished items, shared with the stderr reader so progress stays in sync
    // no matter which stream yt-dlp writes it to.
    let done = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(done_base));
    let app_err = app.clone();
    let stderr_done = done.clone();
    let stderr_task = tokio::spawn(async move {
        let mut last = String::new();
        let mut last_warning: Option<String> = None;
        let mut errors: Vec<String> = Vec::new();
        let mut failed_ids: Vec<String> = Vec::new();
        let mut tail: Vec<String> = Vec::new();
        let mut buf: Vec<u8> = Vec::new();
        loop {
            buf.clear();
            match stderr_reader.read_until(b'\n', &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let line = decode_output(&buf).trim_end().to_string();
            if line.is_empty() {
                continue;
            }
            if let Some(pct) = parse_progress(&line) {
                let _ = app_err.emit(
                    "progress",
                    overall_progress(
                        stderr_done.load(Ordering::Relaxed),
                        pct,
                        total_items,
                    ),
                );
                continue;
            }
            println!("yt-dlp: {}", line);
            let _ = app_err.emit("log", line.clone());
            if line.trim_start().starts_with("ERROR:") {
                if let Some(id) = parse_error_item_id(&line) {
                    if !failed_ids.contains(&id) {
                        failed_ids.push(id);
                    }
                }
                errors.push(line.trim().to_string());
            } else if line.contains("WARNING:") {
                last_warning = Some(line.trim().to_string());
            }
            tail.push(line.clone());
            if tail.len() > 6 {
                tail.remove(0);
            }
            last = line;
        }
        (last, last_warning, errors, failed_ids, tail)
    });

    let mut collected: Vec<String> = Vec::new();
    let mut buf: Vec<u8> = Vec::new();
    loop {
        buf.clear();
        match stdout_reader.read_until(b'\n', &mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let line = decode_output(&buf).trim().to_string();
        if line.is_empty() {
            continue;
        }
        // Progress lines are not file paths.
        if line.starts_with("[download]") || line.starts_with("[#") {
            if let Some(pct) = parse_progress(&line) {
                let _ = app.emit(
                    "progress",
                    overall_progress(done.load(Ordering::Relaxed), pct, total_items),
                );
            }
            continue;
        }
        collected.push(line);
        let finished = done.fetch_add(1, Ordering::Relaxed) + 1;
        let _ = app.emit("progress", overall_progress(finished, 100.0, total_items));
    }

    let (last_stderr, last_warning, errors, failed_ids, stderr_tail) =
        stderr_task.await.unwrap_or_default();

    let status = child.wait().await.map_err(|e| format!("espera fallo: {}", e))?;

    let cancelled = control.cancelled.swap(false, Ordering::SeqCst);
    if let Ok(mut slot) = control.pid.lock() {
        *slot = None;
    }

    Ok(RunOutcome {
        files: collected,
        errors,
        failed_ids,
        cancelled,
        success: status.success(),
        exit_code: status.code(),
        last_stderr: last_stderr.trim().to_string(),
        last_warning,
        stderr_tail,
    })
}

#[derive(Serialize)]
struct PlaylistEntry {
    index: u64,
    title: String,
    id: String,
    duration: Option<f64>,
    thumbnail: String,
}

/// Pull the video id out of `ERROR: [youtube] <id>: message`.
fn parse_error_item_id(line: &str) -> Option<String> {
    let rest = line.trim().strip_prefix("ERROR:")?.trim_start();
    let after_bracket = rest.strip_prefix('[')?;
    let close = after_bracket.find(']')?;
    let tail = after_bracket[close + 1..].trim_start();
    let id = tail.split(':').next()?.trim();
    if id.is_empty() || id.contains(char::is_whitespace) {
        return None;
    }
    Some(id.to_string())
}

/// Shared state of the download currently running, so it can be aborted.
#[derive(Default)]
struct DownloadControl {
    pid: std::sync::Mutex<Option<u32>>,
    cancelled: AtomicBool,
}

fn kill_process_tree(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        base_command("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|e| format!("no se pudo cancelar el proceso: {}", e))?;
    }
    #[cfg(not(windows))]
    {
        base_command("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|e| format!("no se pudo cancelar el proceso: {}", e))?;
    }
    Ok(())
}

/// Default (best) video selector: prefer H.264 + AAC in MP4 for broad
/// webview playback compatibility, then any best-video+audio, then best single.
const BEST_VIDEO_SELECTOR: &str =
    "bv*[vcodec^=avc1][ext=mp4]+ba[acodec^=mp4a][ext=m4a]/bv*+ba/b";

/// Heights offered by the quality preset selector (spec/10-calidad.md).
const QUALITY_HEIGHTS: [u32; 5] = [2160, 1080, 720, 480, 360];

/// Translate a quality preset into a yt-dlp format selector. `None`, empty or
/// `best` keeps the historical best-quality behaviour; a height preset caps
/// the branches at that height and falls back to the best selector last, so a
/// video with nothing below the cap still downloads instead of failing.
fn video_format_selector(quality: Option<&str>) -> Result<String, String> {
    let q = quality.unwrap_or("").trim().to_ascii_lowercase();
    if q.is_empty() || q == "best" {
        return Ok(BEST_VIDEO_SELECTOR.to_string());
    }
    match q.parse::<u32>() {
        Ok(height) if QUALITY_HEIGHTS.contains(&height) => Ok(format!(
            "bv*[vcodec^=avc1][ext=mp4][height<={height}]+ba[acodec^=mp4a][ext=m4a]\
             /bv*[height<={height}]+ba/b[height<={height}]/{BEST_VIDEO_SELECTOR}"
        )),
        _ => Err(format!(
            "Calidad invalida: '{}' (usa best, 2160, 1080, 720, 480 o 360)",
            q
        )),
    }
}

/// Normalize the frontend `kind`: `true` = audio (MP3), `false` = video (MP4).
fn parse_kind(kind: &str) -> Result<bool, String> {
    match kind.trim().to_ascii_lowercase().as_str() {
        "audio" | "mp3" => Ok(true),
        "video" | "mp4" => Ok(false),
        other => Err(format!("Tipo invalido: '{}' (usa audio o video)", other)),
    }
}

/// Numeric parts of a yt-dlp version string (`2026.12.12` -> `[2026, 12, 12]`),
/// compared numerically so `2026.9.1` sorts below `2026.12.12`.
fn parse_version(version: &str) -> Vec<u64> {
    version
        .split(|c: char| !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
        .collect()
}

fn cmp_version(a: &str, b: &str) -> std::cmp::Ordering {
    let pa = parse_version(a);
    let pb = parse_version(b);
    for i in 0..pa.len().max(pb.len()) {
        match pa.get(i).cmp(&pb.get(i)) {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

/// True when `program arg` runs and exits successfully (preflight checks).
fn tool_ok(program: &str, arg: &str) -> bool {
    base_command(program)
        .arg(arg)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn parse_probe_height(output: &str) -> Option<u32> {
    output.trim().lines().next()?.trim().parse().ok()
}

/// Vertical resolution of the first video stream, via ffprobe when present.
fn probe_height(path: &str) -> Option<u32> {
    let output = base_command("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=height",
            "-of",
            "csv=p=0",
            path,
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_probe_height(&String::from_utf8_lossy(&output.stdout))
}

/// Build the yt-dlp download range selector, e.g. `5-20`.
fn playlist_range_args(start: Option<u64>, end: Option<u64>) -> Result<Option<String>, String> {
    let start = start.filter(|v| *v > 0);
    let end = end.filter(|v| *v > 0);
    match (start, end) {
        (Some(a), Some(b)) if b < a => {
            Err("Rango invalido: el fin debe ser mayor o igual que el inicio".to_string())
        }
        (Some(a), Some(b)) => Ok(Some(format!("{}-{}", a, b))),
        (Some(a), None) => Ok(Some(format!("{}-", a))),
        (None, Some(b)) => Ok(Some(format!("1-{}", b))),
        (None, None) => Ok(None),
    }
}

fn pick_thumbnail(value: &serde_json::Value) -> Option<String> {
    if let Some(t) = value.get("thumbnail").and_then(|v| v.as_str()) {
        if !t.is_empty() {
            return Some(t.to_string());
        }
    }
    let thumbs = value.get("thumbnails").and_then(|v| v.as_array())?;
    thumbs
        .iter()
        .rev()
        .find_map(|t| t.get("url").and_then(|v| v.as_str()))
        .filter(|url| !url.is_empty())
        .map(|url| url.to_string())
}

/// Media files in `dir` modified at/after `since` (with a few seconds of slack
/// for filesystem timestamp granularity), ignoring partial downloads.
fn recent_media_files(dir: &std::path::Path, since: std::time::SystemTime) -> Vec<String> {
    let cutoff = since
        .checked_sub(std::time::Duration::from_secs(5))
        .unwrap_or(since);
    let mut found: Vec<String> = Vec::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return found,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        // Only real media outputs count as downloaded; anything else that
        // lands in the folder during the run is not ours to claim.
        if !matches!(
            ext.as_str(),
            "mp3" | "mp4" | "m4a" | "webm" | "mkv" | "opus" | "flac" | "wav" | "mov" | "avi"
                | "3gp"
        ) {
            continue;
        }
        let metadata = entry.metadata();
        if metadata.as_ref().map(|m| m.len()).unwrap_or(0) == 0 {
            continue;
        }
        let modified = metadata
            .and_then(|m| m.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if modified >= cutoff {
            found.push(path.to_string_lossy().to_string());
        }
    }
    found.sort();
    found
}

#[tauri::command]
fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
fn platform() -> String {
    std::env::consts::OS.to_string()
}

/// Version reported by one candidate (`yt-dlp --version` or
/// `python -m yt_dlp --version`), when it runs successfully.
fn candidate_version(program: &str, pre_args: &[String]) -> Option<String> {
    let output = base_command(program)
        .args(pre_args)
        .arg("--version")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let version = decode_output(&output.stdout).trim().to_string();
    (!version.is_empty()).then_some(version)
}

/// Pick the newest yt-dlp available: a stale standalone binary must not win
/// over a newer pip module (that mismatch broke formats repeatedly).
fn resolve_ytdlp() -> Result<(String, Vec<String>, Option<String>), String> {
    let mut candidates: Vec<(String, Vec<String>, String)> = Vec::new();
    if let Some(v) = candidate_version("yt-dlp", &[]) {
        candidates.push(("yt-dlp".to_string(), vec![], v));
    }
    for py in ["python", "python3"] {
        let pre = vec!["-m".to_string(), "yt_dlp".to_string()];
        if let Some(v) = candidate_version(py, &pre) {
            candidates.push((py.to_string(), pre, v));
        }
    }
    candidates.sort_by(|a, b| cmp_version(&a.2, &b.2));
    match candidates.pop() {
        Some((program, args, version)) => Ok((program, args, Some(version))),
        None => Err("yt-dlp no encontrado. Instala yt-dlp (pip install yt-dlp) y asegurate de que python este en PATH.".to_string()),
    }
}

fn parse_progress(line: &str) -> Option<f64> {
    if !line.contains("[download]") || !line.contains('%') {
        return None;
    }
    for token in line.split_whitespace() {
        let t = token.trim_end_matches('%');
        if token.ends_with('%') {
            if let Ok(v) = t.parse::<f64>() {
                return Some(v);
            }
        }
    }
    None
}

#[tauri::command]
async fn download<R: tauri::Runtime>(
    app: AppHandle<R>,
    control: tauri::State<'_, DownloadControl>,
    url: String,
    kind: String,
    quality: Option<String>,
    dest: Option<String>,
    playlist: Option<bool>,
    start: Option<u64>,
    end: Option<u64>,
    retries: Option<u32>,
    items: Option<Vec<u64>>,
) -> Result<DownloadOutcome, String> {
    let clean = url.trim().to_string();
    if clean.is_empty() {
        return Err("URL invalida".to_string());
    }
    let is_audio = parse_kind(&kind)?;
    let quality_cap: Option<u32> = if is_audio {
        None
    } else {
        quality
            .as_deref()
            .and_then(|q| q.trim().parse::<u32>().ok())
            .filter(|h| QUALITY_HEIGHTS.contains(h))
    };
    // Explicit playlist positions (e.g. only the items that failed before).
    let selected: Vec<u64> = items
        .unwrap_or_default()
        .into_iter()
        .filter(|i| *i > 0)
        .take(500)
        .collect();
    let whole_playlist = playlist.unwrap_or(false) || !selected.is_empty();
    let range = if whole_playlist && selected.is_empty() {
        playlist_range_args(start, end)?
    } else {
        None
    };

    let dir = if let Some(d) = dest.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        std::path::PathBuf::from(d)
    } else {
        std::env::temp_dir().join("pilldownloader")
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("mkdir error: {}", e))?;

    let (program, base_args, ytdlp_version) = resolve_ytdlp()?;

    // ffmpeg converts to MP3 and merges separate video+audio streams into
    // MP4; without it every download fails inside yt-dlp with a cryptic
    // error, so fail here with a clear one instead.
    if !tool_ok("ffmpeg", "-version") {
        return Err(
            "ffmpeg no encontrado en PATH: es necesario para MP3 y para fusionar el MP4. Instala ffmpeg y reintenta."
                .to_string(),
        );
    }
    let node_ok = tool_ok("node", "--version");

    // Relative template + `-P` paths: the final file is named after the video
    // title and moves to `dir`, while intermediate/partial files stay in the
    // scratch dir.
    let template = "%(title).180s.%(ext)s".to_string();
    let home_dir = dir.to_string_lossy().to_string();

    // Per-download scratch dir: partial/fragment files never land next to the
    // user's media, so cancelling leaves nothing behind.
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let scratch = std::env::temp_dir()
        .join("pilldownloader")
        .join("parts")
        .join(stamp.to_string());
    let work = scratch.join("work");
    std::fs::create_dir_all(&work).map_err(|e| format!("mkdir temp error: {}", e))?;
    let scratch_path = scratch.clone();
    let scratch = scratch.to_string_lossy().to_string();
    let work = work.to_string_lossy().to_string();
    let archive = format!("{}/archive.txt", scratch);

    let mut args = base_args.clone();
    args.push("-P".to_string());
    args.push(home_dir);
    args.push("-P".to_string());
    args.push(format!("temp:{}", work));
    // Records finished item ids so a retry pass only fetches what is missing.
    args.push("--download-archive".to_string());
    args.push(archive);
    if whole_playlist {
        // Keep going when a single item of the list cannot be downloaded.
        args.push("--ignore-errors".to_string());
    } else {
        args.push("--no-playlist".to_string());
    }
    args.push("--js-runtimes".to_string());
    args.push("node".to_string());
    // `--print` implies `--quiet`, which hides the progress output; ask for it
    // explicitly so the bar follows the real download.
    args.push("--progress".to_string());
    args.push("--newline".to_string());
    args.push("--print".to_string());
    args.push("after_move:filepath".to_string());
    args.push("-o".to_string());
    args.push(template);

    if !selected.is_empty() {
        args.push("--playlist-items".to_string());
        args.push(
            selected
                .iter()
                .map(|i| i.to_string())
                .collect::<Vec<String>>()
                .join(","),
        );
    } else if let Some(range) = range.as_ref() {
        args.push("--playlist-items".to_string());
        args.push(range.clone());
    }

    if is_audio {
        args.push("-x".to_string());
        args.push("--audio-format".to_string());
        args.push("mp3".to_string());
        args.push("--audio-quality".to_string());
        args.push("0".to_string());
    } else {
        args.push("-f".to_string());
        args.push(video_format_selector(quality.as_deref())?);
        args.push("--merge-output-format".to_string());
        args.push("mp4".to_string());
    }
    args.push(clean.clone());

    // Items this run is expected to produce, so the bar spans the whole list
    // instead of jumping back to 0 for every file.
    let expected_items: Option<u64> = if !selected.is_empty() {
        Some(selected.len() as u64)
    } else if whole_playlist {
        match (start.filter(|v| *v > 0), end.filter(|v| *v > 0)) {
            (Some(a), Some(b)) if b >= a => Some(b - a + 1),
            (Some(_), None) => None,
            (None, Some(b)) => Some(b),
            _ => None,
        }
    } else {
        Some(1)
    };

    let quality_suffix = if !is_audio {
        match quality.as_deref().map(|q| q.trim()).filter(|q| !q.is_empty() && *q != "best") {
            Some(q) => format!(", calidad <={}p", q),
            None => String::new(),
        }
    } else {
        String::new()
    };

    let _ = app.emit(
        "log",
        format!(
            "yt-dlp {} ({})",
            ytdlp_version.as_deref().unwrap_or("version desconocida"),
            program
        ),
    );
    if !node_ok {
        let _ = app.emit(
            "log",
            "Aviso: node no encontrado en PATH; algunos sitios (p. ej. YouTube) pueden fallar al resolver formatos.",
        );
    }
    let _ = app.emit(
        "log",
        format!(
            "Iniciando descarga ({}{}{})...",
            if is_audio { "audio" } else { "video" },
            quality_suffix,
            if !selected.is_empty() {
                format!(", {} elemento(s) seleccionado(s)", selected.len())
            } else if let Some(range) = range.as_ref() {
                format!(", lista elementos {}", range)
            } else if whole_playlist {
                ", lista completa".to_string()
            } else {
                String::new()
            }
        ),
    );

    control.cancelled.store(false, Ordering::SeqCst);

    // Playlist runs get extra passes: the scratch archive records what already
    // succeeded, so retries only fetch the items that failed.
    let extra_retries = retries.unwrap_or(2).min(10);
    let max_attempts = if whole_playlist {
        1 + extra_retries as usize
    } else {
        1
    };
    let mut files: Vec<String> = Vec::new();
    let mut failed = 0usize;
    let mut failed_ids: Vec<String> = Vec::new();
    let mut last_error = String::new();
    let mut stderr_tail: Vec<String> = Vec::new();
    // Used to tell files written by this run apart from older ones.
    let run_started = std::time::SystemTime::now();

    for attempt in 1..=max_attempts {
        if control.cancelled.load(Ordering::SeqCst) {
            let _ = std::fs::remove_dir_all(&scratch_path);
            let _ = app.emit("progress", 0.0_f64);
            return Err("Descarga cancelada".to_string());
        }
        if attempt > 1 {
            let _ = app.emit(
                "log",
                format!(
                    "Reintentando los elementos que fallaron (intento {}/{})...",
                    attempt, max_attempts
                ),
            );
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }

        let outcome =
            run_ytdlp(&app, &control, &program, &args, files.len(), expected_items).await?;

        // Partial files of a failed item are useless; keep the archive so the
        // next attempt does not redo what succeeded.
        let _ = std::fs::remove_dir_all(&work);
        let _ = std::fs::create_dir_all(&work);

        if outcome.cancelled {
            let _ = std::fs::remove_dir_all(&scratch_path);
            let _ = app.emit("progress", 0.0_f64);
            return Err("Descarga cancelada".to_string());
        }

        files.extend(outcome.files);
        failed = outcome.errors.len();
        failed_ids = outcome.failed_ids;
        if !outcome.stderr_tail.is_empty() {
            stderr_tail = outcome.stderr_tail;
        }
        if let Some(err) = outcome.errors.last() {
            last_error = err.clone();
        } else if let Some(warn) = outcome.last_warning {
            // yt-dlp can exit cleanly while downloading nothing (e.g. YouTube
            // dropping formats after a failed n-challenge); keep the last
            // warning so the UI explains why instead of a bare "no file".
            let warn = warn.replace("WARNING:", "");
            last_error = format!("aviso de yt-dlp:{}", warn.trim_end());
        }

        if !outcome.success {
            if !outcome.last_stderr.is_empty() {
                last_error = format!(
                    "yt-dlp fallo (codigo {:?}): {}",
                    outcome.exit_code, outcome.last_stderr
                );
            }
            if attempt == max_attempts {
                break;
            }
            continue;
        }

        if failed == 0 || attempt == max_attempts {
            break;
        }
    }

    let _ = std::fs::remove_dir_all(&scratch_path);

    // A run can move files without printing their paths (unusual titles or
    // a yt-dlp build that swallows the print line). Trust the destination:
    // any media file created during this run counts as downloaded.
    if files.is_empty() {
        let found = recent_media_files(&dir, run_started);
        if !found.is_empty() {
            let _ = app.emit(
                "log",
                format!(
                    "yt-dlp no imprimio rutas; {} archivo(s) nuevos en el destino.",
                    found.len()
                ),
            );
            files = found;
        }
    }

    if files.is_empty() {
        return Err(if !last_error.is_empty() {
            format!("no se pudo descargar ningun elemento: {}", last_error)
        } else if let Some(last) = stderr_tail.last().filter(|l| !l.trim().is_empty()) {
            // Nothing was reported as an error, but yt-dlp did say something:
            // show it instead of guessing.
            format!("no se descargo nada; yt-dlp: {}", last.trim())
        } else if whole_playlist {
            // yt-dlp exits cleanly when the range selects nothing from the list.
            "la lista no tenia elementos en el rango pedido (revisa Desde/Hasta)".to_string()
        } else {
            "no se obtuvo ruta final (ningun archivo descargado)".to_string()
        });
    }

    // The preset is a cap with a fallback (spec/10): if nothing existed at
    // or below it, yt-dlp downloaded the best available instead. Say so
    // with the real height so the user is not surprised by a big file.
    if let Some(cap) = quality_cap {
        for file in &files {
            if let Some(height) = probe_height(file) {
                if height > cap {
                    let name = std::path::Path::new(file)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| file.clone());
                    let _ = app.emit(
                        "log",
                        format!(
                            "Aviso de calidad: pediste <={}p pero '{}' quedo a {}p (no habia formato por debajo del tope).",
                            cap, name, height
                        ),
                    );
                }
            }
        }
    }

    let _ = app.emit(
        "log",
        if failed > 0 {
            format!(
                "Descargados {} archivo(s), {} sin completar -> {}",
                files.len(),
                failed,
                files.last().unwrap()
            )
        } else {
            format!("Descargados {} archivo(s) -> {}", files.len(), files.last().unwrap())
        },
    );
    let _ = app.emit("progress", 100.0_f64);

    Ok(DownloadOutcome {
        files,
        failed,
        failed_ids,
    })
}

#[tauri::command]
async fn preview<R: tauri::Runtime>(app: AppHandle<R>, url: String) -> Result<PreviewInfo, String> {
    let clean = url.trim().to_string();
    if clean.is_empty() {
        return Err("URL invalida".to_string());
    }

    let (program, base_args, _) = resolve_ytdlp()?;

    let mut args = base_args.clone();
    args.push("--no-warnings".to_string());
    args.push("--js-runtimes".to_string());
    args.push("node".to_string());
    // Flat extraction keeps this fast and is enough to tell a video from a
    // playlist; only the first entry is fetched.
    args.push("--flat-playlist".to_string());
    args.push("--playlist-items".to_string());
    args.push("1".to_string());
    args.push("-J".to_string());
    args.push(clean.clone());

    let _ = app.emit("log", "Obteniendo preview...".to_string());

    let output =
        match tokio::time::timeout(
            std::time::Duration::from_secs(60),
            async_command(&program).args(&args).output(),
        )
        .await
        {
            Ok(Ok(output)) => output,
            Ok(Err(e)) => return Err(format!("preview fallo al lanzar: {}", e)),
            Err(_) => {
                return Err(
                    "preview tardo demasiado (60 s); revisa tu conexion o la URL".to_string()
                )
            }
        };

    if !output.status.success() {
        let stderr = decode_output(&output.stderr);
        let last = stderr.lines().last().unwrap_or("").trim().to_string();
        return Err(if last.is_empty() {
            format!("yt-dlp fallo (codigo {:?})", output.status.code())
        } else {
            format!("yt-dlp fallo (codigo {:?}): {}", output.status.code(), last)
        });
    }

    let raw = decode_output(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(raw.trim())
        .map_err(|e| format!("preview JSON invalido: {}", e))?;

    let playlist = json.get("_type").and_then(|v| v.as_str()) == Some("playlist");
    let entries = json.get("entries").and_then(|v| v.as_array());
    let first_entry = entries.and_then(|list| list.first());

    let title = json
        .get("title")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            first_entry
                .and_then(|e| e.get("title"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_default();
    if title.is_empty() {
        return Err("no se obtuvo titulo".to_string());
    }

    let thumbnail = pick_thumbnail(&json)
        .or_else(|| first_entry.and_then(pick_thumbnail))
        .unwrap_or_default();

    let playlist_count = json
        .get("playlist_count")
        .and_then(|v| v.as_u64())
        .or_else(|| entries.map(|list| list.len() as u64));

    Ok(PreviewInfo {
        title,
        thumbnail,
        playlist,
        playlist_count,
    })
}

#[tauri::command]
fn cancel_download(control: tauri::State<'_, DownloadControl>) -> Result<(), String> {
    control.cancelled.store(true, Ordering::SeqCst);
    let pid = match control.pid.lock() {
        Ok(slot) => *slot,
        Err(_) => None,
    };
    if let Some(pid) = pid {
        kill_process_tree(pid)?;
    }
    Ok(())
}

#[tauri::command]
async fn playlist_entries<R: tauri::Runtime>(app: AppHandle<R>, url: String) -> Result<Vec<PlaylistEntry>, String> {
    let clean = url.trim().to_string();
    if clean.is_empty() {
        return Err("URL invalida".to_string());
    }

    let (program, base_args, _) = resolve_ytdlp()?;

    let mut args = base_args.clone();
    args.push("--no-warnings".to_string());
    args.push("--js-runtimes".to_string());
    args.push("node".to_string());
    args.push("--flat-playlist".to_string());
    args.push("--playlist-items".to_string());
    args.push("1-500".to_string());
    args.push("-J".to_string());
    args.push(clean);

    let _ = app.emit("log", "Obteniendo titulos de la lista...".to_string());

    let output =
        match tokio::time::timeout(
            std::time::Duration::from_secs(120),
            async_command(&program).args(&args).output(),
        )
        .await
        {
            Ok(Ok(output)) => output,
            Ok(Err(e)) => return Err(format!("listado fallo al lanzar: {}", e)),
            Err(_) => {
                return Err(
                    "listado tardo demasiado (120 s); revisa tu conexion o la URL".to_string()
                )
            }
        };

    if !output.status.success() {
        let stderr = decode_output(&output.stderr);
        let last = stderr.lines().last().unwrap_or("").trim().to_string();
        return Err(if last.is_empty() {
            format!("no se pudo obtener la lista (codigo {:?})", output.status.code())
        } else {
            format!("no se pudo obtener la lista: {}", last)
        });
    }

    let raw = decode_output(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(raw.trim())
        .map_err(|e| format!("listado JSON invalido: {}", e))?;

    let entries = json
        .get("entries")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    Ok(entries
        .iter()
        .enumerate()
        .filter_map(|(i, entry)| {
            let title = entry
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if title.is_empty() {
                return None;
            }
            let index = entry
                .get("playlist_index")
                .and_then(|v| v.as_u64())
                .unwrap_or(i as u64 + 1);
            let id = entry
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let duration = entry.get("duration").and_then(|v| v.as_f64());
            let thumbnail = pick_thumbnail(entry).unwrap_or_default();
            Some(PlaylistEntry {
                index,
                title,
                id,
                duration,
                thumbnail,
            })
        })
        .collect())
}

#[tauri::command]
fn pick_folder<R: tauri::Runtime>(app: AppHandle<R>) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|fp| fp.into_path().ok())
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn log<R: tauri::Runtime>(app: AppHandle<R>, level: String, message: String) {
    println!("{}: {}", level, message);
    let _ = app.emit("log", message);
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(DownloadControl::default())
        .invoke_handler(tauri::generate_handler![
            version,
            platform,
            download,
            preview,
            playlist_entries,
            cancel_download,
            pick_folder,
            log
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_output_restores_windows_code_page_paths() {
        // yt-dlp prints `Arcángel - FN8.mp3` with the single byte 0xE1 for `á`,
        // which is not valid UTF-8 and used to break the reader.
        let raw = b"C:\\Temp\\Arc\xE1ngel - FN8.mp3";
        assert_eq!(decode_output(raw), "C:\\Temp\\Arcángel - FN8.mp3");
    }

    #[test]
    fn decode_output_keeps_utf8() {
        assert_eq!(decode_output("Arcángel".as_bytes()), "Arcángel");
    }

    #[test]
    fn quality_best_keeps_historical_selector() {
        for q in [None, Some(""), Some("best"), Some(" BEST ")] {
            assert_eq!(video_format_selector(q).unwrap(), BEST_VIDEO_SELECTOR);
        }
    }

    #[test]
    fn quality_height_caps_and_falls_back_to_best() {
        let s = video_format_selector(Some("720")).unwrap();
        assert!(s.contains("[height<=720]"), "{}", s);
        assert!(s.ends_with(BEST_VIDEO_SELECTOR), "{}", s);
        for h in QUALITY_HEIGHTS {
            let s = video_format_selector(Some(&h.to_string())).unwrap();
            assert!(s.contains(&format!("[height<={}]", h)), "{}", s);
        }
    }

    #[test]
    fn quality_rejects_unknown_presets() {
        for q in ["999", "720p", "high", "-720"] {
            assert!(video_format_selector(Some(q)).is_err(), "{}", q);
        }
    }

    #[test]
    fn overall_progress_spans_the_whole_list() {
        assert!((overall_progress(1, 50.0, Some(4)) - 37.5).abs() < 1e-9);
        assert!((overall_progress(0, 42.0, Some(1)) - 42.0).abs() < 1e-9);
        assert!((overall_progress(2, 10.0, None) - 10.0).abs() < 1e-9);
        assert_eq!(overall_progress(4, 0.0, Some(4)), 100.0);
    }

    #[test]
    fn kind_accepts_audio_video_and_rejects_unknown() {
        assert!(parse_kind("audio").unwrap());
        assert!(parse_kind(" MP3 ").unwrap());
        assert!(!parse_kind("video").unwrap());
        assert!(!parse_kind("Mp4").unwrap());
        for bad in ["", "gif", "audios"] {
            assert!(parse_kind(bad).is_err(), "{}", bad);
        }
    }

    #[test]
    fn version_compare_is_numeric_not_lexical() {
        use std::cmp::Ordering;
        assert_eq!(cmp_version("2026.12.12", "2026.11.23"), Ordering::Greater);
        assert_eq!(cmp_version("2026.9.1", "2026.12.12"), Ordering::Less);
        assert_eq!(cmp_version("2026.12.12", "2026.12.12"), Ordering::Equal);
    }

    #[test]
    fn probe_height_parses_ffprobe_output() {
        assert_eq!(parse_probe_height("720\n"), Some(720));
        assert_eq!(parse_probe_height(" 1080 "), Some(1080));
        assert_eq!(parse_probe_height(""), None);
        assert_eq!(parse_probe_height("abc"), None);
    }
}
