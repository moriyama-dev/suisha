//! apt sources that are turned off, usually by an upgrade of Ubuntu.
//!
//! The upgrade to a new Ubuntu turns off every source that is not Ubuntu's
//! own. Apps from those sources stay installed at the version they have,
//! and apt has nothing to say about them: no update, no error. Suisha finds
//! such sources, asks each one (without administrator rights, in a folder of
//! its own) whether it has something for this Ubuntu, and turns it on again.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::exec::{find_bin, run, run_streaming};
use crate::managers::apt::parse_showmanual;

const ETC_APT: &str = "/etc/apt";
const PARTS: &str = "sources.list.d";
const BACKUPS: &str = "/var/backups/suisha";

/// What the upgrader appends to a line it turned off in a `.list` file.
const UPGRADE_MARK: &str = "# disabled on upgrade to";

/// Ubuntu releases by codename and version, for computers without the
/// distro-info-data package.
const RELEASES: &[(&str, &str)] = &[
    ("bionic", "18.04"),
    ("focal", "20.04"),
    ("jammy", "22.04"),
    ("kinetic", "22.10"),
    ("lunar", "23.04"),
    ("mantic", "23.10"),
    ("noble", "24.04"),
    ("oracular", "24.10"),
    ("plucky", "25.04"),
    ("questing", "25.10"),
    ("resolute", "26.04"),
    ("stonking", "26.10"),
    ("tenacious", "27.04"),
];
const DISTRO_INFO: &str = "/usr/share/distro-info/ubuntu.csv";

/// This Ubuntu, and the names of the others.
#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    pub codename: String,
    pub version: String,
    known: Vec<(String, String)>,
}

impl Release {
    fn new(os_release: &str, distro_info: &str) -> Option<Release> {
        let field = |name: &str| {
            os_release
                .lines()
                .filter_map(|l| l.split_once('='))
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.trim().trim_matches('"').to_string())
        };
        let mut known: Vec<(String, String)> = RELEASES
            .iter()
            .map(|(c, v)| (c.to_string(), v.to_string()))
            .collect();
        // version,codename,series,... with "24.04 LTS" as the version.
        for line in distro_info.lines().skip(1) {
            let mut fields = line.split(',');
            let version = fields.next().and_then(|v| v.split(' ').next());
            if let (Some(version), Some(series)) = (version, fields.nth(1))
                && !known.iter().any(|(c, _)| c == series)
            {
                known.push((series.to_string(), version.to_string()));
            }
        }
        (field("ID")? == "ubuntu").then_some(())?;
        Some(Release {
            codename: field("VERSION_CODENAME").filter(|c| !c.is_empty())?,
            version: field("VERSION_ID")?,
            known,
        })
    }

    pub fn current() -> Option<Release> {
        Release::new(
            &fs::read_to_string("/etc/os-release").ok()?,
            &fs::read_to_string(DISTRO_INFO).unwrap_or_default(),
        )
    }

    /// `noble` and `noble-updates` become this release's; anything that does
    /// not name an Ubuntu release (`stable`, `/`) stays.
    fn move_suite(&self, suite: &str) -> String {
        for (codename, _) in &self.known {
            if let Some(rest) = suite.strip_prefix(codename.as_str())
                && (rest.is_empty() || rest.starts_with('-') || rest.starts_with('/'))
            {
                return format!("{}{rest}", self.codename);
            }
        }
        suite.to_string()
    }

    /// Some sources keep each release in a folder of its own.
    fn move_uri(&self, uri: &str) -> String {
        uri.split('/')
            .enumerate()
            // 0 to 2 are the scheme, an empty part and the host.
            .map(|(i, part)| {
                if i < 3 {
                    part
                } else if self.known.iter().any(|(c, _)| c == part) {
                    &self.codename
                } else if self.known.iter().any(|(_, v)| v == part) {
                    &self.version
                } else {
                    part
                }
            })
            .collect::<Vec<_>>()
            .join("/")
    }
}

/// A line of a `.list` file.
struct OneLine<'a> {
    kind: &'a str,
    /// With its brackets, or empty.
    options: &'a str,
    uri: &'a str,
    suite: &'a str,
    components: &'a str,
}

fn parse_line(line: &str) -> Option<OneLine<'_>> {
    let (kind, rest) = line.trim().split_once(char::is_whitespace)?;
    if kind != "deb" && kind != "deb-src" {
        return None;
    }
    let rest = rest.trim_start();
    let (options, rest) = if rest.starts_with('[') {
        rest.split_at(rest.find(']')? + 1)
    } else {
        ("", rest)
    };
    let (uri, rest) = rest.trim_start().split_once(char::is_whitespace)?;
    let rest = rest.trim_start();
    let (suite, components) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    (uri.contains(':') && !suite.is_empty()).then_some(OneLine {
        kind,
        options,
        uri,
        suite,
        components: components.trim(),
    })
}

fn move_line(line: &OneLine, release: &Release) -> String {
    [
        line.kind,
        line.options,
        &release.move_uri(line.uri),
        &release.move_suite(line.suite),
        line.components,
    ]
    .iter()
    .filter(|part| !part.is_empty())
    .copied()
    .collect::<Vec<_>>()
    .join(" ")
}

/// The fields of a `.sources` stanza that matter here, each with every word
/// of its value.
fn stanza_fields(lines: &[&str]) -> HashMap<String, Vec<String>> {
    let mut fields: HashMap<String, Vec<String>> = HashMap::new();
    let mut current = String::new();
    for line in lines.iter().filter(|l| !l.starts_with('#')) {
        let value = if line.starts_with([' ', '\t']) {
            line
        } else if let Some((name, value)) = line.split_once(':') {
            current = name.trim().to_lowercase();
            value
        } else {
            continue;
        };
        fields
            .entry(current.clone())
            .or_default()
            .extend(value.split_whitespace().map(str::to_string));
    }
    fields
}

fn turned_off(fields: &HashMap<String, Vec<String>>) -> bool {
    fields
        .get("enabled")
        .and_then(|v| v.first())
        .is_some_and(|v| {
            matches!(
                v.to_lowercase().as_str(),
                "no" | "false" | "without" | "off" | "disable" | "0"
            )
        })
}

/// A stanza turned on, and moved to this release.
fn revive_stanza(lines: &[&str], release: &Release) -> Vec<String> {
    let mut current = String::new();
    lines
        .iter()
        .map(|line| {
            if line.starts_with('#') {
                return line.to_string();
            }
            let (head, value) = if line.starts_with([' ', '\t']) {
                line.split_at(line.len() - line.trim_start().len())
            } else if let Some((name, _)) = line.split_once(':') {
                current = name.trim().to_lowercase();
                line.split_at(name.len() + 1)
            } else {
                return line.to_string();
            };
            let words = |change: &dyn Fn(&str) -> String| {
                let moved: Vec<String> = value.split_whitespace().map(change).collect();
                let space = if head.ends_with(':') { " " } else { "" };
                format!("{head}{space}{}", moved.join(" "))
            };
            match current.as_str() {
                "enabled" => format!("{head} yes"),
                "suites" => words(&|w| release.move_suite(w)),
                "uris" => words(&|w| release.move_uri(w)),
                _ => line.to_string(),
            }
        })
        .collect()
}

/// Line ranges of the stanzas of a `.sources` file.
fn stanzas(lines: &[&str]) -> Vec<std::ops::Range<usize>> {
    let mut found = Vec::new();
    let mut start = None;
    for (i, line) in lines.iter().enumerate() {
        match (line.trim().is_empty(), start) {
            (false, None) => start = Some(i),
            (true, Some(s)) => {
                found.push(s..i);
                start = None;
            }
            _ => {}
        }
    }
    found.extend(start.map(|s| s..lines.len()));
    // A block of comments alone is not a source.
    found.retain(|r| lines[r.clone()].iter().any(|l| !l.starts_with('#')));
    found
}

/// A source that is turned off, and how it looks when it is on.
#[derive(Debug, Clone, PartialEq)]
struct Found {
    id: String,
    uris: Vec<String>,
    /// It named an older Ubuntu.
    moved: bool,
    /// This source alone, turned on.
    text: String,
    /// The file in `sources.list.d` to write, and its new content.
    target: String,
    content: String,
}

impl Found {
    fn name(&self) -> String {
        source_name(self.uris.first().map_or("", String::as_str))
    }

    fn extension(&self) -> &'static str {
        if self.target.ends_with(".sources") {
            "sources"
        } else {
            "list"
        }
    }
}

/// `ppa:owner/name` for a PPA, otherwise the address without `https://`.
fn source_name(uri: &str) -> String {
    let address = uri.split_once("://").map_or(uri, |(_, rest)| rest);
    let parts: Vec<&str> = address
        .split('/')
        .filter(|p| !p.is_empty() && !p.starts_with("$("))
        .collect();
    match parts.as_slice() {
        [
            "ppa.launchpadcontent.net" | "ppa.launchpad.net",
            owner,
            name,
            ..,
        ] => {
            format!("ppa:{owner}/{name}")
        }
        _ => parts.join("/"),
    }
}

/// The same address written with or without `s` and a final slash.
fn plain_uri(uri: &str) -> String {
    let address = uri.split_once("://").map_or(uri, |(_, rest)| rest);
    address.trim_end_matches('/').to_lowercase()
}

fn from_list(file: &str, content: &str, release: &Release) -> Option<Found> {
    let whole_file = file.ends_with(".list.disabled");
    let mut uris = Vec::new();
    let mut moved = false;
    let mut text = Vec::new();
    let mut new = Vec::new();
    for line in content.lines() {
        let off = line
            .strip_prefix("# ")
            .filter(|_| whole_file || line.contains(UPGRADE_MARK))
            .map(|l| l.split(UPGRADE_MARK).next().unwrap_or(l).trim_end());
        if let Some(entry) = off.and_then(parse_line) {
            let on = move_line(&entry, release);
            if entry.kind == "deb" {
                uris.push(release.move_uri(entry.uri));
            }
            moved |= release.move_suite(entry.suite) != entry.suite
                || release.move_uri(entry.uri) != entry.uri;
            text.push(on.clone());
            new.push(on);
        } else if !whole_file {
            new.push(line.to_string());
        }
    }
    (!uris.is_empty()).then(|| Found {
        id: file.to_string(),
        uris,
        moved,
        text: text.join("\n") + "\n",
        target: file.trim_end_matches(".disabled").to_string(),
        content: new.join("\n") + "\n",
    })
}

fn from_sources(file: &str, content: &str, release: &Release) -> Vec<Found> {
    let lines: Vec<&str> = content.lines().collect();
    stanzas(&lines)
        .into_iter()
        .enumerate()
        .filter_map(|(n, range)| {
            let stanza = &lines[range.clone()];
            let fields = stanza_fields(stanza);
            let words = |name: &str| fields.get(name).cloned().unwrap_or_default();
            if !turned_off(&fields) || !words("types").iter().any(|t| t == "deb") {
                return None;
            }
            let on = revive_stanza(stanza, release);
            let mut new: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
            new.splice(range, on.clone());
            Some(Found {
                id: format!("{file}:{}", n + 1),
                uris: words("uris").iter().map(|u| release.move_uri(u)).collect(),
                moved: words("suites").iter().any(|s| release.move_suite(s) != *s)
                    || words("uris").iter().any(|u| release.move_uri(u) != *u),
                text: on.join("\n") + "\n",
                target: file.to_string(),
                content: new.join("\n") + "\n",
            })
        })
        .collect()
}

/// The addresses of the sources that are on.
fn active_uris(file: &str, content: &str) -> Vec<String> {
    if file.ends_with(".sources") {
        let lines: Vec<&str> = content.lines().collect();
        stanzas(&lines)
            .into_iter()
            .map(|range| stanza_fields(&lines[range]))
            .filter(|fields| !turned_off(fields))
            .flat_map(|mut fields| fields.remove("uris").unwrap_or_default())
            .collect()
    } else if file.ends_with(".list") {
        content
            .lines()
            .filter_map(parse_line)
            .filter(|l| l.kind == "deb")
            .map(|l| l.uri.to_string())
            .collect()
    } else {
        Vec::new()
    }
}

fn scan(etc_apt: &Path, release: &Release) -> Vec<Found> {
    let mut files: Vec<(String, String)> = fs::read_dir(etc_apt.join(PARTS))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            Some((name, fs::read_to_string(entry.path()).ok()?))
        })
        .collect();
    files.sort();
    let main = fs::read_to_string(etc_apt.join("sources.list")).unwrap_or_default();
    let active: HashSet<String> = files
        .iter()
        .flat_map(|(name, content)| active_uris(name, content))
        .chain(active_uris("sources.list", &main))
        .map(|uri| plain_uri(&uri))
        .collect();
    files
        .iter()
        .flat_map(|(name, content)| {
            if name.ends_with(".sources") {
                from_sources(name, content, release)
            } else if name.ends_with(".list") || name.ends_with(".list.disabled") {
                from_list(name, content, release).into_iter().collect()
            } else {
                Vec::new()
            }
        })
        // A source that was added again under another name is not missing,
        // and an installation disc is not one to go back to.
        .filter(|f| {
            f.uris.iter().all(|uri| {
                (uri.starts_with("https://") || uri.starts_with("http://"))
                    && !active.contains(&plain_uri(uri))
            })
        })
        .collect()
}

/// An installed package that no source offers in the version it has.
#[derive(Debug, Clone, PartialEq)]
struct Local {
    /// `docker-ce`, or `libc6:i386` when it is not this computer's own
    /// architecture.
    name: String,
    arch: String,
}

/// `apt list --installed`: lines like
/// `docker-ce/now 5:29.8.2-1 amd64 [installed,local]`.
fn parse_local(out: &str) -> Vec<Local> {
    out.lines()
        .filter(|l| l.ends_with(",local]"))
        .filter_map(|l| {
            let (name, rest) = l.split_once('/')?;
            Some(Local {
                name: name.to_string(),
                arch: rest.split_whitespace().nth(2)?.to_string(),
            })
        })
        .collect()
}

/// The packages apt has no source for, the ones the person installed first.
/// The number says how many those are.
fn local_packages() -> (Vec<Local>, usize) {
    let (Some(apt), Some(apt_mark)) = (find_bin("apt"), find_bin("apt-mark")) else {
        return (Vec::new(), 0);
    };
    let limit = Duration::from_secs(60);
    let installed = run(&apt, &["list", "--installed"], limit).stdout;
    let local = parse_local(&installed);
    // Before the first `apt update` nothing has a source, which says
    // nothing about any one package.
    if local.len() * 2 > installed.lines().count() {
        return (Vec::new(), 0);
    }
    let manual = parse_showmanual(&run(&apt_mark, &["showmanual"], limit).stdout);
    let (mut chosen, rest): (Vec<Local>, Vec<Local>) = local.into_iter().partition(|p| {
        manual.contains(&p.name) || manual.contains(&format!("{}:{}", p.name, p.arch))
    });
    let count = chosen.len();
    chosen.extend(rest);
    (chosen, count)
}

/// A source that is turned off.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoppedSource {
    /// The file it is in, with the number of the entry for `.sources`.
    pub id: String,
    /// Its address, or `ppa:owner/name`.
    pub name: String,
}

/// Sources that are turned off, on a computer that has packages without a
/// source. Reads files and apt's own lists; asks nothing on the network.
pub fn stopped() -> Vec<StoppedSource> {
    let Some(release) = Release::current() else {
        return Vec::new();
    };
    let found = scan(Path::new(ETC_APT), &release);
    if found.is_empty() || local_packages().1 == 0 {
        return Vec::new();
    }
    found
        .iter()
        .map(|f| StoppedSource {
            id: f.id.clone(),
            name: f.name(),
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// It has newer versions of packages on this computer.
    Updates,
    /// Packages on this computer come from it; none is newer yet.
    Current,
    /// Nothing on this computer comes from it.
    Unused,
    /// It has nothing for this version of Ubuntu (yet).
    NotReady,
    /// It could not be read.
    Failed,
}

impl State {
    /// Turning the source on brings updates back.
    pub fn useful(self) -> bool {
        matches!(self, State::Updates | State::Current)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    pub id: String,
    pub version: String,
    /// Empty when the source has nothing newer.
    pub new_version: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Checked {
    pub id: String,
    pub name: String,
    pub state: State,
    /// Packages on this computer that this source offers.
    pub packages: Vec<Offer>,
    /// What apt said, when the source could not be read.
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub sources: Vec<Checked>,
    /// Packages the person installed that no source offers: from a
    /// downloaded file, or left over from an older Ubuntu.
    pub without_source: Vec<String>,
}

/// `apt-cache policy`: which of the packages the source offers.
fn parse_policy(out: &str) -> Vec<Offer> {
    let mut offers = Vec::new();
    let mut current = Offer {
        id: String::new(),
        version: String::new(),
        new_version: String::new(),
    };
    let mut offered = false;
    let mut finish = |offer: &Offer, offered: bool| {
        if offered && !offer.version.is_empty() {
            let mut offer = offer.clone();
            if offer.new_version == offer.version {
                offer.new_version.clear();
            }
            offers.push(offer);
        }
    };
    for line in out.lines() {
        if !line.starts_with(' ') {
            finish(&current, offered);
            offered = false;
            current.id = line.trim_end_matches(':').to_string();
            current.version.clear();
            current.new_version.clear();
        } else if let Some(v) = line.trim_start().strip_prefix("Installed: ") {
            current.version = v.replace("(none)", "");
        } else if let Some(v) = line.trim_start().strip_prefix("Candidate: ") {
            current.new_version = v.replace("(none)", "");
        } else if line.contains("://") {
            offered = true;
        }
    }
    finish(&current, offered);
    offers
}

/// A folder that goes away when it is no longer needed.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Scratch, String> {
        use std::os::unix::fs::DirBuilderExt;
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "suisha-sources-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        // Fails when something is there already.
        fs::DirBuilder::new()
            .mode(0o755)
            .create(&dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// apt settings that look at one source only and keep everything in `dir`.
fn probe_config(dir: &str, extension: &str) -> String {
    format!(
        "Dir::Etc::sourcelist \"{dir}/source.{extension}\";\n\
         Dir::Etc::sourceparts \"/dev/null\";\n\
         Dir::State::lists \"{dir}/lists\";\n\
         Dir::Cache \"{dir}/cache\";\n\
         APT::Update::Error-Mode \"any\";\n\
         Acquire::Languages \"none\";\n\
         Acquire::Retries \"0\";\n\
         Acquire::http::Timeout \"15\";\n\
         Acquire::https::Timeout \"15\";\n\
         Debug::NoLocking \"1\";\n\
         #clear APT::Update::Pre-Invoke;\n\
         #clear APT::Update::Post-Invoke;\n\
         #clear APT::Update::Post-Invoke-Success;\n\
         #clear Acquire::IndexTargets::deb::DEP-11;\n\
         #clear Acquire::IndexTargets::deb::DEP-11-icons;\n\
         #clear Acquire::IndexTargets::deb::Contents-deb;\n"
    )
}

/// The lines that say why `apt-get update` failed.
fn update_errors(output: &str) -> String {
    let mut errors: Vec<&str> = output
        .lines()
        .filter_map(|l| l.strip_prefix("E: "))
        .filter(|l| !l.starts_with("Some index files failed"))
        .collect();
    errors.dedup();
    errors.join("\n")
}

/// The source exists, but not for this Ubuntu.
fn not_published(output: &str) -> bool {
    output.contains("does not have a Release file") || output.contains("  404  ")
}

/// Ask one source what it has for the packages in `local`.
fn check(found: &Found, local: &[Local]) -> Checked {
    let mut checked = Checked {
        id: found.id.clone(),
        name: found.name(),
        state: State::Failed,
        packages: Vec::new(),
        message: String::new(),
    };
    match probe(found, local) {
        Ok(packages) => {
            checked.state = if packages.is_empty() {
                State::Unused
            } else if packages.iter().any(|p| !p.new_version.is_empty()) {
                State::Updates
            } else {
                State::Current
            };
            checked.packages = packages;
        }
        Err(output) => {
            if found.moved && not_published(&output) {
                checked.state = State::NotReady;
            }
            checked.message = update_errors(&output);
            if checked.message.is_empty() {
                checked.message = output;
            }
        }
    }
    checked
}

fn probe(found: &Found, local: &[Local]) -> Result<Vec<Offer>, String> {
    let (Some(apt_get), Some(apt_cache)) = (find_bin("apt-get"), find_bin("apt-cache")) else {
        return Err("apt was not found".into());
    };
    let scratch = Scratch::new()?;
    let dir = &scratch.0;
    let write = |name: String, text: &str| {
        fs::write(dir.join(&name), text).map_err(|e| format!("{name}: {e}"))
    };
    for folder in ["lists/partial", "cache/archives/partial"] {
        fs::create_dir_all(dir.join(folder)).map_err(|e| e.to_string())?;
    }
    write(format!("source.{}", found.extension()), &found.text)?;
    write(
        "apt.conf".into(),
        &probe_config(&dir.to_string_lossy(), found.extension()),
    )?;
    let config = dir.join("apt.conf");
    let config = config.to_string_lossy();

    let out = run(
        &apt_get,
        &["-c", &config, "update"],
        Duration::from_secs(60),
    );
    if out.timed_out {
        return Err("The command took too long and was stopped.".into());
    }
    if !out.success {
        return Err(format!("{}\n{}", out.stdout, out.stderr));
    }
    if local.is_empty() {
        return Ok(Vec::new());
    }
    let names: Vec<String> = local
        .iter()
        .map(|p| match p.arch.as_str() {
            "all" => p.name.clone(),
            arch => format!("{}:{arch}", p.name),
        })
        .collect();
    let mut args = vec!["-c", &*config, "policy", "--"];
    args.extend(names.iter().map(String::as_str));
    let out = run(&apt_cache, &args, Duration::from_secs(60));
    if !out.success {
        return Err(out.tail());
    }
    Ok(parse_policy(&out.stdout))
}

/// Ask every source that is turned off what it has for this computer. This
/// connects to those sources, the way `apt update` would if they were on.
pub fn report() -> Report {
    let Some(release) = Release::current() else {
        return Report::default();
    };
    let found = scan(Path::new(ETC_APT), &release);
    let (local, manual) = local_packages();
    let sources: Vec<Checked> = thread::scope(|scope| {
        let running: Vec<_> = found
            .iter()
            .map(|f| scope.spawn(|| check(f, &local)))
            .collect();
        running.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    let offered: HashSet<&str> = sources
        .iter()
        .flat_map(|s| s.packages.iter().map(|p| p.id.as_str()))
        .collect();
    let without_source = local[..manual]
        .iter()
        .map(|p| p.name.as_str())
        .filter(|name| !offered.iter().any(|o| o.split(':').next() == Some(name)))
        .map(str::to_string)
        .collect();
    Report {
        sources,
        without_source,
    }
}

/// Write `content` in place of `path` in one step.
fn replace(path: &Path, content: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    // apt ignores files that end like this.
    let new = PathBuf::from(format!("{}.dpkg-new", path.display()));
    fs::write(&new, content)
        .and_then(|_| fs::set_permissions(&new, fs::Permissions::from_mode(0o644)))
        .and_then(|_| fs::rename(&new, path))
        .map_err(|e| {
            let _ = fs::remove_file(&new);
            format!("{}: {e}", path.display())
        })
}

/// Turn a source on. Returns what undoes it: the file, and what was in it
/// before (nothing when the file is new).
fn turn_on(
    etc_apt: &Path,
    backups: &Path,
    found: &Found,
) -> Result<(PathBuf, Option<String>), String> {
    let path = etc_apt.join(PARTS).join(&found.target);
    let in_place = !found.id.ends_with(".disabled");
    let before = if in_place {
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        fs::create_dir_all(backups)
            .and_then(|_| fs::write(backups.join(format!("{}.{time}", found.target)), &text))
            .map_err(|e| format!("{}: {e}", backups.display()))?;
        Some(text)
    } else if path.exists() {
        return Err(format!("{} is already there", path.display()));
    } else {
        None
    };
    replace(&path, &found.content)?;
    Ok((path, before))
}

/// Turn sources on again, by the ids [`stopped`] gives. Needs root; the
/// `suisha-sources` helper calls this. Only what is already written in
/// `/etc/apt/sources.list.d` can be turned on, and a source that apt cannot
/// read is turned off again.
pub fn enable(ids: &[String], on_line: &mut dyn FnMut(&str)) -> Result<(), String> {
    let release = Release::current().ok_or("This is not Ubuntu.")?;
    let etc_apt = Path::new(ETC_APT);
    let mut failed = Vec::new();
    for id in ids {
        // Read again for every id: the one before may be in the same file.
        let Some(found) = scan(etc_apt, &release).into_iter().find(|f| f.id == *id) else {
            failed.push(format!("{id}: no such source is turned off"));
            continue;
        };
        let (path, before) = match turn_on(etc_apt, Path::new(BACKUPS), &found) {
            Ok(done) => done,
            Err(e) => {
                failed.push(e);
                continue;
            }
        };
        on_line(&format!("{} is on: {}", found.name(), path.display()));
        let list = path.to_string_lossy();
        let args: Vec<String> = [
            "-o",
            &format!("Dir::Etc::sourcelist={list}"),
            "-o",
            "Dir::Etc::sourceparts=-",
            "-o",
            "APT::Get::List-Cleanup=0",
            "-o",
            "APT::Update::Error-Mode=any",
            "-o",
            "DPkg::Lock::Timeout=300",
            "update",
        ]
        .iter()
        .map(|a| a.to_string())
        .collect();
        let out = run_streaming(Path::new("/usr/bin/apt-get"), &args, on_line);
        if !out.success {
            let undone = match before {
                Some(text) => replace(&path, &text),
                None => fs::remove_file(&path).map_err(|e| e.to_string()),
            };
            let mut message = format!("{}: apt could not read it", found.name());
            message += match undone {
                Ok(()) => ", so it was turned off again.",
                Err(_) => ".",
            };
            let errors = update_errors(&format!("{}\n{}", out.stdout, out.stderr));
            failed.push(format!("{message}\n{errors}"));
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release() -> Release {
        Release::new(
            "ID=ubuntu\nVERSION_ID=\"26.04\"\nVERSION_CODENAME=resolute\n",
            "version,codename,series,created\n4.10,Warty Warthog,warty,2004-03-05\n24.04 LTS,Noble Numbat,noble,2023-10-12\n",
        )
        .unwrap()
    }

    const DOCKER: &str = "# This file could not be automatically migrated to a .sources file during the upgrade.\n\
        # Please see sources.list(5) (or https://manpages.ubuntu.com/manpages/man5/sources.list.5.html)\n\
        # for details on how to migrate manually.\n\
        \n\
        # deb [arch=amd64 signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu noble stable\n";

    const PPA: &str = "Types: deb\nURIs: https://ppa.launchpadcontent.net/deadsnakes/ppa/ubuntu/\nSuites: noble noble-proposed\nComponents: main\nEnabled: no\nSigned-By: -----BEGIN PGP PUBLIC KEY BLOCK-----\n .\n mQINBFl8fYEBEADQmGZ6pDrwY9iH9DVlwNwTOvOZ7q7lHXPl\n -----END PGP PUBLIC KEY BLOCK-----\n";

    #[test]
    fn knows_releases_from_both_lists() {
        let r = release();
        assert_eq!(r.codename, "resolute");
        assert_eq!(r.move_suite("warty"), "resolute");
        assert_eq!(r.move_suite("noble-updates"), "resolute-updates");
        assert_eq!(r.move_suite("noblest"), "noblest");
        assert_eq!(r.move_suite("stable"), "stable");
        assert_eq!(r.move_suite("/"), "/");
        assert_eq!(
            r.move_uri("https://packages.microsoft.com/ubuntu/22.04/prod"),
            "https://packages.microsoft.com/ubuntu/26.04/prod"
        );
        // A host is never changed.
        assert_eq!(r.move_uri("https://noble/noble"), "https://noble/resolute");
        assert_eq!(Release::new("ID=debian\nVERSION_ID=13\n", ""), None);
    }

    #[test]
    fn a_list_the_upgrade_put_aside() {
        let f = from_list("docker.list.disabled", DOCKER, &release()).unwrap();
        assert_eq!(f.id, "docker.list.disabled");
        assert_eq!(f.target, "docker.list");
        assert_eq!(f.name(), "download.docker.com/linux/ubuntu");
        assert!(f.moved);
        let on = "deb [arch=amd64 signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu resolute stable\n";
        assert_eq!(f.text, on);
        assert_eq!(f.content, on);
    }

    #[test]
    fn a_line_that_was_a_comment_before_stays_out() {
        let content = "# deb [signed-by=/k.gpg] https://nvidia.github.io/libnvidia-container/stable/deb/$(ARCH) /\n\
            # #deb [signed-by=/k.gpg] https://nvidia.github.io/libnvidia-container/experimental/deb/$(ARCH) /\n";
        let f = from_list("nvidia.list.disabled", content, &release()).unwrap();
        assert_eq!(
            f.content,
            "deb [signed-by=/k.gpg] https://nvidia.github.io/libnvidia-container/stable/deb/$(ARCH) /\n"
        );
        assert!(!f.moved);
        assert_eq!(f.name(), "nvidia.github.io/libnvidia-container/stable/deb");
    }

    #[test]
    fn lines_an_older_upgrade_turned_off() {
        let content = "# Added by hand\n\
            # deb http://example.com/apt jammy main # disabled on upgrade to noble\n\
            # deb-src http://example.com/apt jammy main\n";
        let f = from_list("example.list", content, &release()).unwrap();
        assert_eq!(f.target, "example.list");
        assert_eq!(
            f.content,
            "# Added by hand\ndeb http://example.com/apt resolute main\n# deb-src http://example.com/apt jammy main\n"
        );
        // A line someone commented out is their decision.
        assert_eq!(
            from_list(
                "own.list",
                "# deb http://example.com/apt noble main\n",
                &release()
            ),
            None
        );
    }

    #[test]
    fn a_stanza_that_is_off() {
        let content = format!(
            "# Two sources\n\nTypes: deb\nURIs: https://a.example/\nSuites: stable\nComponents: main\n\n{PPA}"
        );
        let found = from_sources("mixed.sources", &content, &release());
        assert_eq!(found.len(), 1);
        let f = &found[0];
        assert_eq!(f.id, "mixed.sources:2");
        assert_eq!(f.name(), "ppa:deadsnakes/ppa");
        assert!(f.moved);
        assert!(f.text.contains("Suites: resolute resolute-proposed\n"));
        assert!(f.text.contains("Enabled: yes\n"));
        // The key and the other source are untouched.
        assert!(f.text.contains("\n .\n mQINBFl8fYEBEADQ"));
        assert!(f.content.starts_with(
            "# Two sources\n\nTypes: deb\nURIs: https://a.example/\nSuites: stable\n"
        ));
        assert_eq!(
            active_uris("mixed.sources", &content),
            vec!["https://a.example/"]
        );
        // Turning it on leaves nothing to find.
        assert!(from_sources("mixed.sources", &f.content, &release()).is_empty());
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("suisha-apt-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join(PARTS)).unwrap();
        dir
    }

    #[test]
    fn scans_and_turns_on() {
        let dir = folder("scan");
        let put = |name: &str, text: &str| fs::write(dir.join(PARTS).join(name), text).unwrap();
        put("docker.list.disabled", DOCKER);
        put("deadsnakes.sources", PPA);
        put("deadsnakes.sources.save", PPA);
        put(
            "disc.sources",
            "Enabled: no\nTypes: deb\nURIs: cdrom:[Ubuntu 22.04.3 LTS]/\nSuites: jammy\nComponents: main\n",
        );
        // Added again by hand after the upgrade.
        put(
            "tail.list",
            "deb https://pkgs.tailscale.com/stable/ubuntu resolute main\n",
        );
        put(
            "tail.list.disabled",
            "# deb https://pkgs.tailscale.com/stable/ubuntu/ noble main\n",
        );
        let ids = |dir: &Path| -> Vec<String> {
            scan(dir, &release()).into_iter().map(|f| f.id).collect()
        };
        assert_eq!(
            ids(&dir),
            vec!["deadsnakes.sources:1", "docker.list.disabled"]
        );

        let backups = dir.join("backups");
        for f in scan(&dir, &release()) {
            turn_on(&dir, &backups, &f).unwrap();
        }
        assert!(ids(&dir).is_empty());
        assert!(dir.join(PARTS).join("docker.list").is_file());
        // The file from the upgrade stays; an edited one has a copy.
        assert!(dir.join(PARTS).join("docker.list.disabled").is_file());
        let copies: Vec<_> = fs::read_dir(&backups).unwrap().flatten().collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(fs::read_to_string(copies[0].path()).unwrap(), PPA);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn does_not_replace_a_file_that_is_there() {
        let dir = folder("keep");
        let parts = dir.join(PARTS);
        fs::write(parts.join("docker.list.disabled"), DOCKER).unwrap();
        fs::write(parts.join("docker.list"), "# mine\n").unwrap();
        let f = &scan(&dir, &release())[0];
        assert!(turn_on(&dir, &dir.join("backups"), f).is_err());
        assert_eq!(
            fs::read_to_string(parts.join("docker.list")).unwrap(),
            "# mine\n"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn packages_without_a_source() {
        let out = "Listing...\n\
            apt/resolute-security,now 3.2.1 amd64 [installed,upgradable to: 3.2.2]\n\
            docker-ce/now 5:29.8.2-1~ubuntu.24.04~noble amd64 [installed,local]\n\
            mfcj1012dwpdrv/now 3.5.0-1 i386 [installed,local]\n\
            zoom/now 6.5.11.4015 amd64 [installed,local]\n";
        let names: Vec<String> = parse_local(out)
            .into_iter()
            .map(|p| format!("{} {}", p.name, p.arch))
            .collect();
        assert_eq!(
            names,
            vec!["docker-ce amd64", "mfcj1012dwpdrv i386", "zoom amd64"]
        );
    }

    #[test]
    fn what_a_source_offers() {
        let out = "docker-ce:\n  Installed: 5:29.8.2-1\n  Candidate: 5:29.10.2-1\n  Version table:\n\
            \x20    5:29.10.2-1 500\n        500 https://download.docker.com/linux/ubuntu resolute/stable amd64 Packages\n\
            \x20*** 5:29.8.2-1 100\n        100 /var/lib/dpkg/status\n\
            docker-buildx-plugin:\n  Installed: 0.37.1-1\n  Candidate: 0.37.1-1\n  Version table:\n\
            \x20*** 0.37.1-1 500\n        500 https://download.docker.com/linux/ubuntu resolute/stable amd64 Packages\n        100 /var/lib/dpkg/status\n\
            zoom:\n  Installed: 6.5.11\n  Candidate: 6.5.11\n  Version table:\n\
            \x20*** 6.5.11 100\n        100 /var/lib/dpkg/status\n";
        let offer = |id: &str, version: &str, new: &str| Offer {
            id: id.into(),
            version: version.into(),
            new_version: new.into(),
        };
        assert_eq!(
            parse_policy(out),
            vec![
                offer("docker-ce", "5:29.8.2-1", "5:29.10.2-1"),
                offer("docker-buildx-plugin", "0.37.1-1", ""),
            ]
        );
    }

    #[test]
    fn why_a_source_failed() {
        let missing = "Err:2 https://download.docker.com/linux/ubuntu nosuch Release\n  404  Not Found [IP: 192.0.2.1 443]\nReading package lists...\n\nE: The repository 'https://download.docker.com/linux/ubuntu nosuch Release' does not have a Release file.\n";
        assert!(not_published(missing));
        let key = "\nE: Failed to fetch https://a.example/InRelease  NO_PUBKEY 7EA0A9C3F273FCD8\nE: Some index files failed to download. They have been ignored, or old ones used instead.\n";
        assert!(!not_published(key));
        assert_eq!(
            update_errors(key),
            "Failed to fetch https://a.example/InRelease  NO_PUBKEY 7EA0A9C3F273FCD8"
        );
    }
}
