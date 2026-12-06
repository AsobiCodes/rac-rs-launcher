//! Download of the game for a new install: the latest RAC-RS RELEASE (never the main branch) of AsobiCodes/rac-rs, asset `rac-rs-<VER>.zip`,
//! unpacked into the chosen folder. The zip holds one top folder `rac-rs-<VER>/`; it is stripped. Entries that would leave the folder are refused.
//! The disc setup (the setup script, setup.ps1 or setup.sh, through the engine) is NOT done here: the folder is added to the library and the normal flow takes over.
use crate::library;
use crate::releases::{self, Asset, Release, ReleaseError, ReleaseSource, Transfer};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const STAGE_LOOKUP: u8 = 0;
pub const STAGE_DOWNLOAD: u8 = 1;
pub const STAGE_UNPACK: u8 = 2;

/// The oldest game version the launcher installs: every release from 0.2.1 on has a zip with a checksum and a setup script (setup.ps1 or setup.sh) that takes -Console -Iso
/// -SkipHash -NoShortcut (0.2.0 and 0.1.x are tags only).
pub const MIN_INSTALLABLE: &str = "0.2.1";
/// Linux: the first release whose setup.sh speaks the launcher's protocol (--apply-update, --finish-only, --pinned-toolchain ...). Older zips
/// need the system's Rust and -dev packages and would fail, or (an ignored --apply-update) rebuild the old version and report success.
pub const MIN_INSTALLABLE_LINUX: &str = "0.4.1";

/// The oldest installable version on this system.
pub fn min_installable(windows: bool) -> &'static str {
    if windows {
        MIN_INSTALLABLE
    } else {
        MIN_INSTALLABLE_LINUX
    }
}

/// A clear message when `version` is older than the Linux setup of RAC-RS (None = fine). Windows: never (its lookup and list rules stay as they were).
pub fn too_old_message(windows: bool, version: &str) -> Option<String> {
    if windows {
        return None;
    }
    let min = MIN_INSTALLABLE_LINUX;
    (crate::update::compare_version(version, min) == std::cmp::Ordering::Less)
        .then(|| format!("Version {version} cannot be installed on Linux: the Linux setup of RAC-RS starts with version {min}. Pick version {min} or newer."))
}

/// The oldest installable version of `game` on this system (R&C 1: the table above; the other games: their own `min_version`).
pub fn min_for(windows: bool, game: &crate::games::GameDef) -> &'static str {
    if game.id == "rac1" {
        min_installable(windows)
    } else {
        game.min_version
    }
}

/// One line of the version picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installable {
    pub version: String,
    pub date: String,
    pub prerelease: bool,
    pub notes: String,
}

/// The versions that can be installed, newest first: no drafts, prereleases only with `show_test`, a `rac-rs-<ver>.zip` with a sha256 digest, >= MIN_INSTALLABLE.
pub fn installable(list: &[Release], show_test: bool) -> Vec<Installable> {
    installable_for(cfg!(windows), list, show_test)
}

/// `installable` for either system (tests check both on any host).
pub fn installable_for(windows: bool, list: &[Release], show_test: bool) -> Vec<Installable> {
    installable_for_game(windows, crate::games::game_by_id("rac1").unwrap_or(&crate::games::GAMES[0]), list, show_test)
}

/// `installable_for` for one game: its `<zip_prefix>-<ver>.zip`, its minimum version.
pub fn installable_for_game(windows: bool, game: &crate::games::GameDef, list: &[Release], show_test: bool) -> Vec<Installable> {
    let min = min_for(windows, game);
    let mut v: Vec<Installable> = list
        .iter()
        .filter(|r| !r.draft && (show_test || !r.prerelease))
        .filter(|r| crate::update::compare_version(&r.version(), min) != std::cmp::Ordering::Less)
        .filter(|r| r.asset(&format!("{}-{}.zip", game.zip_prefix, r.version())).map(|a| releases::digest_hex(a).is_some()).unwrap_or(false))
        .map(|r| Installable { version: r.version(), date: r.date(), prerelease: r.prerelease, notes: r.notes() })
        .collect();
    v.sort_by(|a, b| crate::update::compare_version(&b.version, &a.version));
    v.dedup_by(|a, b| a.version == b.version);
    v
}

/// What the picker shows by default: the newest entry (a test version only when it is the only kind there is).
pub fn default_pick(v: &[Installable]) -> Option<&Installable> {
    v.iter().find(|i| !i.prerelease).or_else(|| v.first())
}

/// Folder name suggested for a version: "Ratchet & Clank" for the newest, "Ratchet & Clank <ver>" for an older one.
pub fn folder_name(version: &str, newest: Option<&str>) -> String {
    match newest {
        Some(n) if n != version => format!("Ratchet & Clank {version}"),
        _ => "Ratchet & Clank".to_string(),
    }
}

/// A running (or finished) game download; the UI polls it every frame.
pub struct GameDl {
    pub transfer: Arc<Transfer>,
    pub stage: Arc<AtomicU8>,
    pub started: Instant,
    pub dest: PathBuf,
    pub version: Arc<Mutex<String>>,
    pub result: Arc<Mutex<Option<Result<String, ReleaseError>>>>,
}

impl GameDl {
    pub fn start(src: ReleaseSource, dest: PathBuf, want: Option<String>) -> GameDl {
        Self::start_game(crate::games::game_by_id("rac1").unwrap_or(&crate::games::GAMES[0]), src, dest, want)
    }
    pub fn start_game(game: &'static crate::games::GameDef, src: ReleaseSource, dest: PathBuf, want: Option<String>) -> GameDl {
        let dl = GameDl {
            transfer: Transfer::new(),
            stage: Arc::new(AtomicU8::new(STAGE_LOOKUP)),
            started: Instant::now(),
            dest: dest.clone(),
            version: Arc::new(Mutex::new(String::new())),
            result: Arc::new(Mutex::new(None)),
        };
        let (t, st, ver, res) = (dl.transfer.clone(), dl.stage.clone(), dl.version.clone(), dl.result.clone());
        std::thread::spawn(move || {
            let r = run_game(game, &src, &dest, want.as_deref(), &t, &st, &ver);
            if let Ok(mut g) = res.lock() {
                *g = Some(r);
            }
        });
        dl
    }
    pub fn take_result(&self) -> Option<Result<String, ReleaseError>> {
        self.result.lock().ok().and_then(|mut g| g.take())
    }
    pub fn cancel(&self) {
        self.transfer.cancel.store(true, Ordering::Relaxed);
    }
}

/// `rac-rs-<VER>.zip` of the release (the exact name first, then the only `rac-rs-*.zip` that is not the launcher).
pub fn game_asset(r: &Release) -> Option<&Asset> {
    game_asset_for("rac-rs", r)
}

/// `<prefix>-<VER>.zip` of the release (R&C 2: prefix `rac-rs2`; the prefix always ends at the `-`, so `rac-rs-` never matches `rac-rs2-`).
pub fn game_asset_for<'a>(prefix: &str, r: &'a Release) -> Option<&'a Asset> {
    let exact = format!("{prefix}-{}.zip", r.version());
    let start = format!("{prefix}-");
    r.asset(&exact).or_else(|| r.assets.iter().find(|a| a.name.starts_with(&start) && a.name.ends_with(".zip") && !a.name.contains("launcher")))
}

/// Looks up the release, downloads the zip into `<dest>/.racl_download/`, unpacks it into `dest`, removes the zip. Returns the version.
pub fn run(src: &ReleaseSource, dest: &Path, want: Option<&str>, t: &Transfer, stage: &AtomicU8, version: &Mutex<String>) -> Result<String, ReleaseError> {
    run_game(crate::games::game_by_id("rac1").unwrap_or(&crate::games::GAMES[0]), src, dest, want, t, stage, version)
}

/// `run` for one game (its zip name; the Linux minimum applies to R&C 1 only).
pub fn run_game(game: &crate::games::GameDef, src: &ReleaseSource, dest: &Path, want: Option<&str>, t: &Transfer, stage: &AtomicU8, version: &Mutex<String>) -> Result<String, ReleaseError> {
    stage.store(STAGE_LOOKUP, Ordering::Relaxed);
    if let Some(m) = want.and_then(|v| if game.id == "rac1" { too_old_message(cfg!(windows), v) } else { None }) {
        return Err(ReleaseError::Msg(m));
    }
    let rel = match want {
        None => src.latest()?,
        Some(v) => src.list()?.into_iter().find(|r| !r.draft && r.version() == v).ok_or(ReleaseError::NotFound)?,
    };
    let asset = game_asset_for(game.zip_prefix, &rel).ok_or_else(|| ReleaseError::Bad("the release has no game zip".into()))?.clone();
    if let Ok(mut g) = version.lock() {
        *g = rel.version();
    }
    let tmp = dest.join(".racl_download");
    let zip = tmp.join(&asset.name);
    stage.store(STAGE_DOWNLOAD, Ordering::Relaxed);
    let r = releases::download(src, &asset, &zip, t).and_then(|_| {
        stage.store(STAGE_UNPACK, Ordering::Relaxed);
        unpack(&zip, dest, t)
    });
    let _ = std::fs::remove_dir_all(&tmp);
    r.map(|_| rel.version())
}

/// A zip entry name as a safe relative path: no `..`, no root, no drive letter. None = refuse.
pub fn safe_rel(name: &str) -> Option<PathBuf> {
    let n = name.replace('\\', "/");
    if n.starts_with('/') || n.contains(':') {
        return None;
    }
    let mut out = PathBuf::new();
    for part in n.split('/') {
        match part {
            "" | "." => {}
            ".." => return None,
            p => out.push(p),
        }
    }
    if out.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    Some(out)
}

/// The single top folder every entry lives in, if there is one (`rac-rs-0.3.2/`).
pub fn common_top(names: &[String]) -> Option<String> {
    let mut top: Option<String> = None;
    for n in names {
        let n = n.replace('\\', "/");
        let first = n.trim_start_matches('/').split('/').next().unwrap_or("");
        if first.is_empty() || !n.trim_start_matches('/').contains('/') && !n.ends_with('/') {
            return None; // a file at the top level: nothing to strip
        }
        match &top {
            None => top = Some(first.to_string()),
            Some(t) if t == first => {}
            _ => return None,
        }
    }
    top
}

/// Unpacks `zip` into `dest` (top folder stripped). Progress in `t` (uncompressed bytes). On any error or cancel the files written so far are removed.
pub fn unpack(zip: &Path, dest: &Path, t: &Transfer) -> Result<(), ReleaseError> {
    let f = File::open(zip).map_err(|e| releases::io_error(&e))?;
    let mut ar = zip::ZipArchive::new(f).map_err(damaged)?;
    let mut names = Vec::new();
    let mut total = 0u64;
    for i in 0..ar.len() {
        let e = ar.by_index(i).map_err(damaged)?;
        names.push(entry_name(&e)?);
        total += e.size();
    }
    // refuse before writing anything
    for n in &names {
        if safe_rel(n).is_none() {
            return Err(unsafe_path(n));
        }
    }
    let top = common_top(&names);
    t.done.store(0, Ordering::Relaxed);
    t.total.store(total.max(1), Ordering::Relaxed);
    let mut written: Vec<PathBuf> = Vec::new();
    let mut made: Vec<PathBuf> = Vec::new();
    let r = unpack_entries(&mut ar, dest, top.as_deref(), t, &mut written, &mut made);
    if r.is_err() {
        for p in written.iter().rev() {
            let _ = std::fs::remove_file(p);
        }
        // every folder this unpack made, deepest first (zip folder entries and grandparents of files included), so "Nothing was kept"
        // is true and a retry into the same folder finds it free (review RVX1-2); remove_dir only takes empty folders
        made.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
        for d in &made {
            let _ = std::fs::remove_dir(d);
        }
    }
    r
}

/// `create_dir_all(dir)`, noting every folder it makes below `dest` (folders that already exist, and `dest` itself, are never noted).
fn make_dirs(dest: &Path, dir: &Path, made: &mut Vec<PathBuf>) -> Result<(), ReleaseError> {
    let mut missing: Vec<PathBuf> = Vec::new();
    let mut d = Some(dir);
    while let Some(p) = d {
        if p == dest || !p.starts_with(dest) || p.exists() {
            break;
        }
        missing.push(p.to_path_buf());
        d = p.parent();
    }
    std::fs::create_dir_all(dir).map_err(|e| releases::io_error(&e))?;
    made.extend(missing.into_iter().rev());
    Ok(())
}

/// The text of a zip that cannot be read (review RVX1-5: it is the download, not the release information).
fn damaged(e: impl std::fmt::Display) -> ReleaseError {
    ReleaseError::Msg(format!("The downloaded zip is damaged ({e}). Click Try again to download it again."))
}

fn unsafe_path(n: &str) -> ReleaseError {
    ReleaseError::Msg(format!("The downloaded zip holds an unsafe path ({n}), so it was not unpacked."))
}

fn unpack_entries(ar: &mut zip::ZipArchive<File>, dest: &Path, top: Option<&str>, t: &Transfer, written: &mut Vec<PathBuf>, made: &mut Vec<PathBuf>) -> Result<(), ReleaseError> {
    let mut buf = vec![0u8; 256 * 1024];
    let mut done = 0u64;
    for i in 0..ar.len() {
        let mut e = ar.by_index(i).map_err(damaged)?;
        let name = entry_name(&e)?;
        let rel = safe_rel(&name).ok_or_else(|| unsafe_path(&name))?;
        let rel = match top {
            Some(tp) => rel.strip_prefix(tp).map(Path::to_path_buf).unwrap_or(rel),
            None => rel,
        };
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dest.join(&rel);
        if e.is_dir() {
            make_dirs(dest, &target, made)?;
            continue;
        }
        if let Some(p) = target.parent() {
            make_dirs(dest, p, made)?;
        }
        let mut out = File::create(&target).map_err(|e| releases::io_error(&e))?;
        written.push(target.clone());
        loop {
            if t.cancel.load(Ordering::Relaxed) {
                return Err(ReleaseError::Cancelled);
            }
            let n = e.read(&mut buf).map_err(damaged)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n]).map_err(|e| releases::io_error(&e))?;
            done += n as u64;
            t.done.store(done, Ordering::Relaxed);
        }
        drop(out);
        set_exec_bits(&target, e.unix_mode(), &name)?;
    }
    Ok(())
}

/// Linux: a zip keeps the file mode of each entry; setup.sh and friends must stay runnable.
/// The stored mode is cut to `& 0o755` (a zip made on Windows by Python or 7-Zip often stores 0666 / 0777, which must not make the game files
/// writable for everybody); entries without a stored mode get 0644, and every `.sh` script is made 0755 either way.
/// A file system that refuses chmod (CIFS / FUSE mounts) is not an error for ordinary files; for a `.sh` it is only when the file is not
/// runnable anyway. On Windows files carry no mode: nothing to do.
#[cfg(unix)]
fn unix_file_mode(mode: Option<u32>, name: &str) -> u32 {
    let m = mode.map(|m| m & 0o755).unwrap_or(0o644);
    if name.ends_with(".sh") {
        m | 0o755
    } else {
        m
    }
}

#[cfg(unix)]
fn set_exec_bits(target: &Path, mode: Option<u32>, name: &str) -> Result<(), ReleaseError> {
    use std::os::unix::fs::PermissionsExt;
    let m = unix_file_mode(mode, name);
    match std::fs::set_permissions(target, std::fs::Permissions::from_mode(m)) {
        Ok(()) => Ok(()),
        Err(e) => {
            let runnable = std::fs::metadata(target).map(|md| md.permissions().mode() & 0o111 != 0).unwrap_or(false);
            if !name.ends_with(".sh") || runnable {
                Ok(())
            } else {
                Err(releases::io_error(&e))
            }
        }
    }
}

#[cfg(not(unix))]
fn set_exec_bits(_target: &Path, _mode: Option<u32>, _name: &str) -> Result<(), ReleaseError> {
    Ok(())
}

fn entry_name<R: Read + ?Sized>(e: &zip::read::ZipFile<'_, R>) -> Result<String, ReleaseError> {
    e.name().map(|n| n.into_owned()).map_err(|_| ReleaseError::Msg("The downloaded zip holds a file name that is not valid text, so it was not unpacked.".into()))
}

/// True when `dest` can take a fresh unpack: missing, empty, or already only holding our download folder.
pub fn folder_is_free(dest: &Path) -> bool {
    match std::fs::read_dir(dest) {
        Err(_) => !dest.exists(),
        Ok(rd) => rd.filter_map(|e| e.ok()).all(|e| e.file_name() == ".racl_download"),
    }
}

/// After a successful unpack: the folder must now look like a release tree.
pub fn looks_unpacked(dest: &Path) -> bool {
    library::is_release_tree(dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("racl_gdl_{n}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            for (n, b) in entries {
                if n.ends_with('/') {
                    w.add_directory(*n, o).unwrap();
                } else {
                    w.start_file(*n, o).unwrap();
                    w.write_all(b).unwrap();
                }
            }
            w.finish().unwrap();
        }
        buf.into_inner()
    }

    fn good(_: &str, hex: &str) -> Option<String> {
        Some(format!("sha256:{hex}"))
    }

    #[test]
    fn paths_are_guarded() {
        assert_eq!(safe_rel("rac-rs-0.3.2/a/b.txt"), Some(PathBuf::from("rac-rs-0.3.2").join("a").join("b.txt")));
        assert_eq!(safe_rel("a\\b.txt"), Some(PathBuf::from("a").join("b.txt")));
        for bad in ["../x", "a/../../x", "/etc/passwd", "C:/x", "C:\\x", "a/..\\..\\x"] {
            assert_eq!(safe_rel(bad), None, "{bad}");
        }
    }

    #[test]
    fn top_folder_is_found_only_when_shared() {
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(common_top(&v(&["rac-rs-0.3.2/", "rac-rs-0.3.2/VERSION", "rac-rs-0.3.2/x/y"])).as_deref(), Some("rac-rs-0.3.2"));
        assert_eq!(common_top(&v(&["rac-rs-0.3.2/VERSION", "other/y"])), None);
        assert_eq!(common_top(&v(&["VERSION", "a/b"])), None);
    }

    #[test]
    fn release_zip_is_downloaded_unpacked_and_cleaned() {
        let rel = scratch("rel");
        let dest = scratch("dest").join("game");
        let script = format!("rac-rs-9.9.9/{}", library::SETUP_SCRIPT);
        let zip = make_zip(&[
            ("rac-rs-9.9.9/", b""),
            ("rac-rs-9.9.9/VERSION", b"9.9.9\n"),
            (script.as_str(), b"# setup"),
            ("rac-rs-9.9.9/oracle/stubs.txt", b"stub"),
        ]);
        releases::write_test_release(&rel, "v9.9.9", "notes", &[("rac-rs-9.9.9.zip", &zip), ("rac-rs-launcher-windows-x64.exe", b"MZ")], &good);
        let src = ReleaseSource::Folder(rel.clone());
        let t = Transfer::default();
        let stage = AtomicU8::new(0);
        let ver = Mutex::new(String::new());
        assert_eq!(run(&src, &dest, None, &t, &stage, &ver).unwrap(), "9.9.9");
        assert_eq!(std::fs::read_to_string(dest.join("VERSION")).unwrap(), "9.9.9\n");
        assert_eq!(std::fs::read_to_string(dest.join("oracle").join("stubs.txt")).unwrap(), "stub");
        assert!(looks_unpacked(&dest));
        assert!(!dest.join(".racl_download").exists() && !dest.join("rac-rs-9.9.9").exists());
        assert!(folder_is_free(&dest) == false);
        let _ = std::fs::remove_dir_all(&rel);
        let _ = std::fs::remove_dir_all(dest.parent().unwrap());
    }

    #[test]
    fn traversal_zip_is_refused_and_writes_nothing() {
        let d = scratch("evil");
        let zp = d.join("evil.zip");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(&zp, make_zip(&[("rac-rs-1/ok.txt", b"x"), ("rac-rs-1/../../escape.txt", b"bad")])).unwrap();
        let dest = d.join("out");
        let r = unpack(&zp, &dest, &Transfer::default());
        assert!(matches!(r, Err(ReleaseError::Msg(ref m)) if m.contains("unsafe path")), "{r:?}");
        assert!(!dest.join("ok.txt").exists() && !d.join("escape.txt").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Review RVX1-2: a cancel (or a damaged entry) mid-unpack removes the folders the unpack made too (zip folder entries and the
    /// grandparents of files), so the folder is free again for a retry; folders that were there before stay.
    #[test]
    fn a_cancelled_unpack_leaves_no_folders() {
        let d = scratch("cancel");
        std::fs::create_dir_all(&d).unwrap();
        let zp = d.join("game.zip");
        std::fs::write(
            &zp,
            make_zip(&[
                ("rac-rs-1/", b""),
                ("rac-rs-1/empty/", b""),
                ("rac-rs-1/a/b/", b""),
                ("rac-rs-1/rac-rs/src/engine/x.rs", b"fn x() {}"),
                ("rac-rs-1/VERSION", b"1.0.0"),
            ]),
        )
        .unwrap();
        let dest = d.join("game");
        std::fs::create_dir_all(dest.join(".racl_download")).unwrap();
        let t = Transfer::default();
        t.cancel.store(true, Ordering::Relaxed);
        assert_eq!(unpack(&zp, &dest, &t), Err(ReleaseError::Cancelled));
        let left: Vec<_> = std::fs::read_dir(&dest).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name()).collect();
        assert_eq!(left, vec![std::ffi::OsString::from(".racl_download")], "only the folder that was there before stays");
        assert!(folder_is_free(&dest));
        // the same unpack without the cancel works into the same folder
        let t = Transfer::default();
        unpack(&zp, &dest, &t).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("rac-rs").join("src").join("engine").join("x.rs")).unwrap(), "fn x() {}");
        assert!(dest.join("empty").is_dir() && dest.join("a").join("b").is_dir());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn bad_digest_and_missing_asset_leave_the_folder_clean() {
        let rel = scratch("badrel");
        let dest = scratch("baddest").join("game");
        let zip = make_zip(&[("rac-rs-1.0.0/VERSION", b"1.0.0")]);
        releases::write_test_release(&rel, "v1.0.0", "", &[("rac-rs-1.0.0.zip", &zip)], &|_, _| Some(format!("sha256:{}", "1".repeat(64))));
        let src = ReleaseSource::Folder(rel.clone());
        let (t, st, v) = (Transfer::default(), AtomicU8::new(0), Mutex::new(String::new()));
        assert_eq!(run(&src, &dest, None, &t, &st, &v), Err(ReleaseError::DigestMismatch));
        assert!(folder_is_free(&dest));
        releases::write_test_release(&rel, "v1.0.0", "", &[("something.txt", b"x")], &good);
        assert!(matches!(run(&src, &dest, None, &t, &st, &v), Err(ReleaseError::Bad(_))));
        assert_eq!(run(&ReleaseSource::Folder(scratch("nothing")), &dest, None, &t, &st, &v), Err(ReleaseError::NotFound));
        let _ = std::fs::remove_dir_all(&rel);
        let _ = std::fs::remove_dir_all(dest.parent().unwrap());
    }

    #[test]
    fn version_list_is_filtered_sorted_and_defaulted() {
        let hex = "ab".repeat(32);
        let rel = |tag: &str, draft: bool, pre: bool, asset: Option<&str>, digest: bool| -> String {
            let assets = match asset {
                Some(a) => format!(r#"[{{"name":"{a}","size":5,"browser_download_url":"u","digest":{}}}]"#, if digest { format!("\"sha256:{hex}\"") } else { "null".into() }),
                None => "[]".into(),
            };
            format!(r#"{{"tag_name":"{tag}","draft":{draft},"prerelease":{pre},"published_at":"2026-10-0{}T10:00:00Z","assets":{assets}}}"#, tag.len() % 9)
        };
        let json = format!(
            "[{}]",
            [
                rel("v0.3.2-rc1", false, true, Some("rac-rs-0.3.2-rc1.zip"), true),
                rel("v0.3.1", false, false, Some("rac-rs-0.3.1.zip"), true),
                rel("v0.3.0", false, false, Some("rac-rs-0.3.0.zip"), true),
                rel("v0.2.2", false, false, Some("rac-rs-0.2.2.zip"), true),
                rel("v0.2.1", false, false, Some("rac-rs-0.2.1.zip"), true),
                rel("v0.2.0", false, false, None, false),
                rel("v0.1.3", false, false, Some("rac-rs-0.1.3.zip"), true),
                rel("v0.4.0", true, false, Some("rac-rs-0.4.0.zip"), true),
                rel("v0.2.3", false, false, Some("rac-rs-0.2.3.zip"), false),
            ]
            .join(",")
        );
        let list = releases::parse_release_list(&json).unwrap();
        let v: Vec<String> = installable_for(true, &list, false).iter().map(|i| i.version.clone()).collect();
        assert_eq!(v, ["0.3.1", "0.3.0", "0.2.2", "0.2.1"]);
        let t = installable_for(true, &list, true);
        assert_eq!(t[0].version, "0.3.2-rc1");
        assert!(t[0].prerelease && t.len() == 5);
        assert_eq!(default_pick(&t).unwrap().version, "0.3.1");
        assert_eq!(installable_for(true, &list, false)[3].date.len(), 10);
        // Linux: only the releases whose setup.sh speaks the launcher's protocol (review S3); `installable` follows the host
        assert!(installable_for(false, &list, true).is_empty());
        assert_eq!(installable(&list, false).len(), if cfg!(windows) { 4 } else { 0 });
        assert_eq!(folder_name("0.2.2", Some("0.3.1")), "Ratchet & Clank 0.2.2");
        assert_eq!(folder_name("0.3.1", Some("0.3.1")), "Ratchet & Clank");
        assert_eq!(default_pick(&[]), None);
    }

    #[test]
    fn an_older_version_is_installed_by_its_number() {
        let rel = scratch("old");
        let dest = scratch("olddest").join("g");
        // the oldest version this system installs (Linux: 0.4.1, review S3)
        let old = min_installable(cfg!(windows));
        let script = format!("rac-rs-{old}/{}", library::SETUP_SCRIPT);
        let z = make_zip(&[(format!("rac-rs-{old}/VERSION").as_str(), format!("{old}\n").as_bytes()), (script.as_str(), b"#")]);
        releases::write_test_release(&rel, &format!("v{old}"), "", &[(format!("rac-rs-{old}.zip").as_str(), &z)], &good);
        let latest = std::fs::read_to_string(rel.join("latest.json")).unwrap();
        std::fs::write(rel.join("releases.json"), format!("[{latest}]")).unwrap();
        let src = ReleaseSource::Folder(rel.clone());
        let (t, st, v) = (Transfer::default(), AtomicU8::new(0), Mutex::new(String::new()));
        assert_eq!(run(&src, &dest, Some(old), &t, &st, &v).unwrap(), old);
        assert_eq!(std::fs::read_to_string(dest.join("VERSION")).unwrap(), format!("{old}\n"));
        if cfg!(windows) {
            assert_eq!(run(&src, &scratch("olddest2"), Some("0.1.0"), &t, &st, &v), Err(ReleaseError::NotFound));
        } else {
            // an older release is refused with a message before anything is looked up
            let e = run(&src, &scratch("olddest2"), Some("0.1.0"), &t, &st, &v);
            assert!(matches!(e, Err(ReleaseError::Msg(ref m)) if m.contains("0.4.1")), "{e:?}");
        }
        let _ = std::fs::remove_dir_all(&rel);
        let _ = std::fs::remove_dir_all(dest.parent().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn scripts_stay_runnable_after_unpacking() {
        use std::os::unix::fs::PermissionsExt;
        let d = scratch("exec");
        std::fs::create_dir_all(&d).unwrap();
        let zp = d.join("rel.zip");
        // setup.sh is stored without any mode; the game exe is stored 0755; a plain file 0644 (0600 would stay 0600).
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            let plain = zip::write::SimpleFileOptions::default();
            w.start_file("rac-rs-9.9.9/setup.sh", plain).unwrap();
            w.write_all(b"#!/bin/sh\n").unwrap();
            w.start_file("rac-rs-9.9.9/VERSION", plain.unix_permissions(0o600)).unwrap();
            w.write_all(b"9.9.9\n").unwrap();
            w.start_file("rac-rs-9.9.9/tools/helper", plain.unix_permissions(0o755)).unwrap();
            w.write_all(b"x").unwrap();
            w.start_file("rac-rs-9.9.9/tools/other.sh", plain.unix_permissions(0o644)).unwrap();
            w.write_all(b"x").unwrap();
            w.finish().unwrap();
        }
        std::fs::write(&zp, buf.into_inner()).unwrap();
        let dest = d.join("out");
        unpack(&zp, &dest, &Transfer::default()).unwrap();
        let mode = |p: &str| std::fs::metadata(dest.join(p)).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode("setup.sh") & 0o755, 0o755, "setup.sh must be runnable");
        assert_eq!(mode("VERSION"), 0o600);
        assert_eq!(mode("tools/helper"), 0o755);
        assert_eq!(mode("tools/other.sh") & 0o755, 0o755);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn linux_refuses_old_game_versions_with_a_clear_message() {
        assert_eq!(min_installable(true), "0.2.1");
        assert_eq!(min_installable(false), "0.4.1");
        assert_eq!(too_old_message(true, "0.2.1"), None);
        assert_eq!(too_old_message(true, "0.1.0"), None, "Windows keeps its old rules");
        assert_eq!(too_old_message(false, "0.4.1"), None);
        assert_eq!(too_old_message(false, "0.5.0"), None);
        assert_eq!(too_old_message(false, "0.10.0"), None);
        let m = too_old_message(false, "0.4.0").unwrap();
        assert!(m.contains("0.4.0") && m.contains("Linux") && m.contains("0.4.1 or newer"), "{m}");
        assert!(too_old_message(false, "0.3.9").is_some());
        // a 0.4.1 release and a 0.4.0 release: only the first is offered on Linux, both on Windows
        let rel = |tag: &str| format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"published_at":"2026-10-28T10:00:00Z","assets":[{{"name":"rac-rs-{}.zip","size":5,"browser_download_url":"u","digest":"sha256:{}"}}]}}"#, &tag[1..], "ab".repeat(32));
        let list = releases::parse_release_list(&format!("[{},{}]", rel("v0.4.1"), rel("v0.4.0"))).unwrap();
        assert_eq!(installable_for(false, &list, false).iter().map(|i| i.version.as_str()).collect::<Vec<_>>(), ["0.4.1"]);
        assert_eq!(installable_for(true, &list, false).iter().map(|i| i.version.as_str()).collect::<Vec<_>>(), ["0.4.1", "0.4.0"]);
    }

    #[cfg(unix)]
    #[test]
    fn unpacked_file_modes_are_cut_to_0755() {
        // review N1: a zip from Windows tools stores 0666 / 0777
        assert_eq!(unix_file_mode(Some(0o666), "data/x.bin"), 0o644);
        assert_eq!(unix_file_mode(Some(0o777), "build/release/rac-rs"), 0o755);
        assert_eq!(unix_file_mode(Some(0o775), "tools/helper"), 0o755);
        assert_eq!(unix_file_mode(Some(0o600), "VERSION"), 0o600);
        assert_eq!(unix_file_mode(None, "README.txt"), 0o644);
        assert_eq!(unix_file_mode(None, "setup.sh"), 0o755);
        assert_eq!(unix_file_mode(Some(0o666), "play.sh"), 0o755, "scripts are runnable but never group/world writable");
        assert_eq!(unix_file_mode(Some(0o664), "tools/x.sh"), 0o755);
    }

    #[cfg(unix)]
    #[test]
    fn a_file_system_that_refuses_chmod_is_not_fatal_for_plain_files() {
        // chmod on a path that vanished fails like a refusing mount: plain file = fine, a .sh that is not runnable = error
        let d = scratch("nochmod");
        std::fs::create_dir_all(&d).unwrap();
        let gone = d.join("nothing_here");
        assert!(set_exec_bits(&gone, Some(0o644), "data/x.bin").is_ok());
        assert!(set_exec_bits(&gone, None, "setup.sh").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn rac2_has_its_own_zip_name_and_minimum() {
        let r2 = crate::games::game_by_id("rac2").unwrap();
        let rel = |name: &str, tag: &str| -> Release {
            let j = format!(r#"{{"tag_name":"{tag}","assets":[{{"name":"{name}","size":1,"browser_download_url":"x","digest":"sha256:{}"}}]}}"#, "a".repeat(64));
            serde_json::from_str(&j).unwrap()
        };
        let r = rel("rac-rs2-0.1.0.zip", "v0.1.0");
        assert_eq!(game_asset_for("rac-rs2", &r).map(|a| a.name.as_str()), Some("rac-rs2-0.1.0.zip"));
        // the R&C 1 name rule never takes an R&C 2 zip and the other way round
        assert!(game_asset_for("rac-rs", &r).is_none());
        assert!(game_asset_for("rac-rs2", &rel("rac-rs-0.5.1.zip", "v0.5.1")).is_none());
        for windows in [true, false] {
            assert_eq!(installable_for_game(windows, r2, &[r.clone()], false).iter().map(|i| i.version.clone()).collect::<Vec<_>>(), vec!["0.1.0"]);
            assert!(installable_for_game(windows, r2, &[rel("rac-rs-0.5.1.zip", "v0.5.1")], false).is_empty());
        }
        assert_eq!((min_for(true, r2), min_for(false, r2)), ("0.1.0", "0.1.0"));
    }
}
