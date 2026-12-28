//! Turns apt sources on again for Suisha. Installed as
//! `/usr/lib/suisha/suisha-sources` and run through pkexec (polkit action
//! dev.moriyama.suisha.sources) from the window, through sudo from a
//! terminal, or by root.
//!
//! Usage: suisha-sources ID...
//! An ID names a source in `/etc/apt/sources.list.d` that is turned off, as
//! `suisha sources --json` lists it. Addresses and file contents are not
//! accepted.

use std::io::Write;

fn main() {
    // SAFETY: nothing else runs yet that could read the environment.
    unsafe {
        std::env::set_var("PATH", "/usr/sbin:/usr/bin:/sbin:/bin");
    }
    let ids: Vec<String> = std::env::args().skip(1).collect();
    if ids.is_empty() {
        eprintln!("suisha-sources: say which source to turn on");
        std::process::exit(64);
    }
    let result = suisha_core::apt_sources::enable(&ids, &mut |line| {
        println!("{line}");
        let _ = std::io::stdout().flush();
    });
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
