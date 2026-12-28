//! `sources`: apt sources that are turned off, and turning them on again.

use suisha_core::apt_sources::{self, Checked, Report, State};
use suisha_core::managers;
use suisha_core::model::ManagerId;
use suisha_core::{privileged, system};

use crate::args::Args;
use crate::run::{self, print_json, say};
use crate::text::{table, tr};

fn versions(source: &Checked) -> Vec<Vec<String>> {
    source
        .packages
        .iter()
        .filter(|p| !p.new_version.is_empty())
        .map(|p| {
            vec![
                format!("    apt:{}", p.id),
                format!("{} -> {}", p.version, p.new_version),
            ]
        })
        .collect()
}

fn state_line(source: &Checked) -> String {
    match source.state {
        State::Updates => tr!(
            "has updates for apps on this computer:",
            "このコンピューターのアプリの更新があります："
        ),
        State::Current => tr!(
            "apps on this computer come from here; nothing newer yet",
            "ここから入れたアプリがあります。新しい版はまだありません"
        ),
        State::Unused => tr!(
            "nothing on this computer comes from here",
            "ここから入れたものはありません"
        ),
        State::NotReady => tr!(
            "has nothing for this version of Ubuntu yet",
            "このバージョンの Ubuntu 向けは、まだありません"
        ),
        State::Failed => tr!("could not be read", "読み取れませんでした"),
    }
}

fn show(report: &Report) {
    if report.sources.is_empty() {
        println!(
            "{}",
            tr!(
                "No software source is turned off.",
                "オフになっている入手元はありません。"
            )
        );
    }
    for source in &report.sources {
        println!("{}", source.name);
        println!("  {}", state_line(source));
        print!("{}", table(&versions(source)));
        if source.state == State::Failed {
            for line in source.message.lines() {
                println!("    {line}");
            }
        }
    }
    if report.sources.iter().any(|s| s.state.useful()) {
        println!();
        println!(
            "{}",
            tr!(
                "Get these updates again: suisha sources enable",
                "更新を受け取れるように戻すには：suisha sources enable"
            )
        );
    }
    if !report.without_source.is_empty() {
        let list = report.without_source.join(" ");
        println!();
        println!(
            "{}",
            tr!(
                "No source offers these, so apt does not update them. They came from a downloaded file, or are left over from an older Ubuntu:",
                "次のものはどの入手元にもないため、apt では更新されません。ファイルから直接入れたものか、以前の Ubuntu から残っているものです："
            )
        );
        println!("  {list}");
    }
}

/// The sources a person means by `names`: an id, a name, or a part of one
/// that fits a single source.
fn choose<'a>(sources: &'a [Checked], names: &[String]) -> Result<Vec<&'a Checked>, String> {
    let mut chosen: Vec<&Checked> = Vec::new();
    for name in names {
        let exact = sources.iter().find(|s| s.id == *name || s.name == *name);
        let part = name.to_lowercase();
        let fits: Vec<&Checked> = match exact {
            Some(s) => vec![s],
            None => sources
                .iter()
                .filter(|s| {
                    s.id.to_lowercase().contains(&part) || s.name.to_lowercase().contains(&part)
                })
                .collect(),
        };
        match fits.as_slice() {
            [one] => {
                if !chosen.iter().any(|c| c.id == one.id) {
                    chosen.push(one);
                }
            }
            [] => {
                return Err(tr!(
                    "No source that is turned off is called {name}.",
                    "{name} という、オフになっている入手元はありません。"
                ));
            }
            many => {
                let list: Vec<&str> = many.iter().map(|s| s.name.as_str()).collect();
                let list = list.join(", ");
                return Err(tr!(
                    "{name} fits more than one source: {list}",
                    "{name} に当てはまる入手元が複数あります：{list}"
                ));
            }
        }
    }
    Ok(chosen)
}

fn enable(args: &Args, names: &[String]) -> Result<i32, String> {
    let report = apt_sources::report();
    let chosen: Vec<&Checked> = if names.is_empty() {
        report.sources.iter().filter(|s| s.state.useful()).collect()
    } else {
        choose(&report.sources, names)?
    };
    // One that cannot be read would only make apt complain from now on.
    if let Some(source) = chosen
        .iter()
        .find(|s| matches!(s.state, State::NotReady | State::Failed))
    {
        let line = state_line(source);
        let name = &source.name;
        return Err(tr!(
            "{name} was not turned on: it {line}.",
            "{name} はオンにしていません：{line}。"
        ));
    }
    if chosen.is_empty() {
        say(
            args,
            tr!(
                "No source needs to be turned on.",
                "オンに戻す必要のある入手元はありません。"
            ),
        );
        return Ok(0);
    }
    for source in &chosen {
        say(args, &source.name);
        for row in table(&versions(source)).lines() {
            say(args, row);
        }
    }
    let ids: Vec<String> = chosen.iter().map(|s| s.id.clone()).collect();
    let code = run::execute(
        args,
        &[privileged::enable_sources_step(&ids)?],
        "enable-sources",
    )?;
    if code == 0 && !args.dry_run {
        say(
            args,
            tr!(
                "Install the updates with: suisha update",
                "更新を入れるには：suisha update"
            ),
        );
    }
    Ok(code)
}

pub fn sources(args: &Args) -> Result<i32, String> {
    if managers::binary(ManagerId::Apt).is_none() {
        return Err(tr!(
            "This is about apt, which this computer does not have.",
            "これは apt のための機能ですが、このコンピューターにはありません。"
        ));
    }
    let words: Vec<&str> = args.positional.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["show"] => {
            let report = apt_sources::report();
            if args.json {
                print_json(&report);
            } else {
                show(&report);
            }
            Ok(0)
        }
        ["enable", ..] => enable(args, &args.positional[1..]),
        ["hide"] => {
            system::hide_stopped_sources()?;
            say(
                args,
                tr!(
                    "Suisha no longer mentions the sources that are turned off now. `suisha sources` still lists them.",
                    "今オフになっている入手元のことは、今後お知らせしません。`suisha sources` では引き続き見られます。"
                ),
            );
            Ok(0)
        }
        _ => Err(tr!(
            "Use: suisha sources, suisha sources enable [NAME...], suisha sources hide",
            "使い方：suisha sources、suisha sources enable [名前...]、suisha sources hide"
        )),
    }
}

/// The line about them in `status`.
pub fn status_line(names: &[String]) -> String {
    let list = names.join(", ");
    tr!(
        "Software sources are turned off, so apps from them may get no updates: {list}\n  Check them with: suisha sources",
        "オフになっている入手元があり、そこから入れたアプリは更新されないおそれがあります：{list}\n  確認するには：suisha sources"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(id: &str, name: &str) -> Checked {
        Checked {
            id: id.into(),
            name: name.into(),
            state: State::Updates,
            packages: vec![],
            message: String::new(),
        }
    }

    #[test]
    fn finds_a_source_by_a_part_of_its_name() {
        let all = [
            source("docker.list.disabled", "download.docker.com/linux/ubuntu"),
            source("a.sources:1", "ppa:one/stable"),
            source("b.sources:1", "ppa:two/stable"),
        ];
        let ids = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
            choose(&all, &names).map(|l| l.iter().map(|s| s.id.clone()).collect::<Vec<_>>())
        };
        assert_eq!(ids(&["Docker"]).unwrap(), vec!["docker.list.disabled"]);
        assert_eq!(
            ids(&["ppa:two/stable", "docker", "docker"]).unwrap(),
            vec!["b.sources:1", "docker.list.disabled"]
        );
        assert!(ids(&["stable"]).is_err());
        assert!(ids(&["zoom"]).is_err());
    }
}
