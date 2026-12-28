//! `firmware`: firmware updates from fwupd, installed only when asked for.

use suisha_core::exec::find_bin;
use suisha_core::firmware::{self, FirmwareUpdate};

use crate::args::Args;
use crate::run::{self, print_json, say};
use crate::text::{table, tr};

fn rows(list: &[FirmwareUpdate]) -> String {
    let rows: Vec<Vec<String>> = list
        .iter()
        .map(|u| {
            vec![
                format!("  {}", u.name),
                format!("{} -> {}", u.version, u.new_version),
                if u.restart {
                    tr!("needs a restart", "再起動が必要")
                } else {
                    String::new()
                },
            ]
        })
        .collect();
    table(&rows)
}

/// For `status` and `updates`. Empty when nothing is waiting.
pub fn lines(list: &[FirmwareUpdate]) -> Vec<String> {
    if list.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), tr!("Firmware", "ファームウェア")];
    lines.extend(rows(list).lines().map(str::to_string));
    lines.push(format!(
        "  {}",
        tr!(
            "Not part of `suisha update`. Install with: suisha firmware update",
            "`suisha update` では入りません。入れるには：suisha firmware update"
        )
    ));
    lines
}

fn choose(all: Vec<FirmwareUpdate>, names: &[String]) -> Result<Vec<FirmwareUpdate>, String> {
    if names.is_empty() {
        return Ok(all);
    }
    for name in names {
        if !all.iter().any(|u| u.id == *name || u.name == *name) {
            return Err(tr!(
                "No firmware update is waiting for {name}.",
                "{name} のファームウェアの更新はありません。"
            ));
        }
    }
    Ok(all
        .into_iter()
        .filter(|u| names.contains(&u.id) || names.contains(&u.name))
        .collect())
}

fn update(args: &Args, names: &[String]) -> Result<i32, String> {
    let chosen = choose(firmware::updates(), names)?;
    if chosen.is_empty() {
        say(
            args,
            tr!(
                "No firmware update is waiting.",
                "ファームウェアの更新はありません。"
            ),
        );
        return Ok(0);
    }
    for line in rows(&chosen).lines() {
        say(args, line);
    }
    say(
        args,
        tr!(
            "Keep the computer plugged in and switched on until this is done. If the disk is encrypted, have its recovery key at hand: new system firmware can make the computer ask for it.",
            "終わるまで、電源につないだまま、電源を切らないでください。ディスクを暗号化している場合は、回復キーを手元に用意してください。システムのファームウェアを更新すると、入力を求められることがあります。"
        ),
    );
    let code = run::execute(args, &firmware::update_steps(&chosen)?, "update-firmware")?;
    if code == 0 && !args.dry_run && !firmware::waiting_for_restart().is_empty() {
        say(
            args,
            tr!(
                "Restart the computer to finish.",
                "完了するには、コンピューターを再起動してください。"
            ),
        );
    }
    Ok(code)
}

pub fn firmware(args: &Args) -> Result<i32, String> {
    if !cfg!(target_os = "linux") || find_bin("fwupdmgr").is_none() {
        return Err(tr!(
            "Firmware updates need fwupd, which this computer does not have.",
            "ファームウェアの更新には fwupd が必要ですが、このコンピューターにはありません。"
        ));
    }
    let words: Vec<&str> = args.positional.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["show"] => {
            let list = firmware::updates();
            if args.json {
                print_json(&list);
            } else if list.is_empty() {
                println!(
                    "{}",
                    tr!(
                        "No firmware update is waiting.",
                        "ファームウェアの更新はありません。"
                    )
                );
            } else {
                print!("{}", rows(&list));
                println!(
                    "{}",
                    tr!(
                        "Install with: suisha firmware update",
                        "入れるには：suisha firmware update"
                    )
                );
            }
            Ok(0)
        }
        ["update", ..] => update(args, &args.positional[1..]),
        _ => Err(tr!(
            "Use: suisha firmware, suisha firmware update [DEVICE...]",
            "使い方：suisha firmware、suisha firmware update [デバイス...]"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_devices_by_name_or_id() {
        let all = || {
            ["System Firmware", "UEFI dbx"]
                .iter()
                .enumerate()
                .map(|(i, name)| FirmwareUpdate {
                    id: format!("{i:040}"),
                    name: name.to_string(),
                    ..Default::default()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(choose(all(), &[]).unwrap().len(), 2);
        let one = choose(all(), &["UEFI dbx".into()]).unwrap();
        assert_eq!(one[0].id, format!("{:040}", 1));
        assert_eq!(choose(all(), &[format!("{:040}", 0)]).unwrap().len(), 1);
        assert!(choose(all(), &["SSD".into()]).is_err());
        assert!(lines(&[]).is_empty());
    }
}
