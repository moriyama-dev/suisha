English | [日本語](README.ja.md)

# Suisha

[Report a problem or suggest an idea](https://github.com/moriyama-dev/suisha/issues)

Suisha (水車, "water wheel") keeps the software on Ubuntu and macOS up to date by itself.
It brings the package managers you already use into one window, so you can search, install, update and remove apps without remembering which tool each one came from.
On a server, or over SSH, the same thing is one command: `suisha`.

| | Works with |
|---|---|
| **Ubuntu** 22.04 or later | **apt**, **snap**, **Flatpak** and **Homebrew** (on Linux) |
| **macOS** 13 Ventura or later | **Homebrew** (formulae and casks) and the **Mac App Store** (through [mas](https://github.com/mas-cli/mas)). Updates to **macOS itself** are shown too |

Suisha is free and open source. It sends nothing about you or your computer on its own, and every command it runs (`brew upgrade`, `apt-get upgrade` and so on) is shown to you. A [problem report](#reporting-a-problem) leaves your computer only when you press Send, after you have read it.

![The Home page of Suisha, with automatic updates turned on](docs/updates.png)

## What it does

- **Automatic updates.** Every hour unless you choose otherwise: every 3, 6 or 12 hours, every day, or one day a week. The system's own timer (systemd on Ubuntu, launchd on macOS) starts Suisha at that time, even when its window is closed, and updates everything. You get a notification when updates were installed or something failed. While the window is open, Suisha also looks for new updates every 30 minutes.
- **A check when the computer starts.** A minute or two after you log in, Suisha looks for updates and shows a notification when some are waiting. It is on from the start; turn off **Check for updates when the computer starts** in **Settings**, or run `suisha autostart off`. With automatic updates on, it runs one instead.
- **Clean up after updating** (Ubuntu). After every update, Suisha also removes the apt packages that nothing uses any more, such as old kernels (`apt autoremove`). It is on from the start; turn it off in **Settings**, or run `suisha cleanup --auto off`.
- **Update everything at once**, or only the packages you pick. Ubuntu's phased updates, which apt installs later on its own, are listed separately so that the count shows only what can be installed now. On macOS, apps from the Mac App Store are listed too, and their **Open App Store** button takes you straight to the App Store's Updates page.
- **Search every package manager at once** and install from the results.
- **See what you installed**, grouped by package manager, and remove what you no longer need. Dependencies and base system packages are left out, so they cannot be removed by accident.
- **Set up a new computer.** Save the list of your apps to a file, open it on a new or reinstalled computer, and Suisha installs whatever is missing in one go.
- **Notices that save a trip to the terminal** (Ubuntu): when Ubuntu needs a restart to finish updating, when packages are no longer needed (one button removes them), and when Flatpak has no app catalogue yet (one button adds Flathub).
- **Apps that quietly stopped getting updates** (Ubuntu). An upgrade to a new version of Ubuntu turns off every apt source that is not Ubuntu's own, such as those of Docker, the GitHub CLI or a PPA. Their apps then stay at the version they have, and apt reports nothing. Suisha notices, checks what those sources have for you, and turns them on again with one button ([details](#sources-an-upgrade-of-ubuntu-turned-off)).
- **Firmware** (Ubuntu). Updates that [fwupd](https://fwupd.org/) has for the computer's own firmware, docks, drives and other devices are shown too. They are never part of **Update all** or of automatic updates; you install them one at a time ([details](#firmware-updates)).
- **Everything a Mac has waiting, in one window** (macOS). Next to Homebrew and the App Store, Suisha shows what macOS's own Software Update has waiting (the system, Safari, the command line tools) with a button that opens Software Update. It also tells you when macOS or the App Store is set not to install updates automatically, so nothing is left waiting without your knowing.
- **History** of every install, removal and update, including the automatic ones. You choose how long entries are kept: 3, 30, 100 or 400 days, any number of days you type in, forever, or not at all. The default is 100 days.
- **Problems are easy to report.** When something fails, Suisha says what to do where it knows the reason, and two buttons send the details to the developer: one opens a GitHub issue, the other needs no account.
- English and Japanese.

Suisha keeps no package catalog of its own. Everything comes from the package managers on your computer, so it shows exactly what they would.

![Searching all package managers at once](docs/search.png)

## On a server, or in a terminal

The `suisha` command does what the window does, without a desktop. It comes with the window, and on a server it installs on its own as the small `suisha-cli` package ([Install](#ubuntu)).

```console
$ suisha status
Suisha 0.6.1

Updates
  apt   7 updates waiting  61 installed
  snap  up to date         4 installed
  Install them with: suisha update

Automatic updates
  every day at 03:00
  Package managers: all
  Next run: 2026-11-25 03:03
  Last run: 2026-11-24 03:15
```

| | |
|---|---|
| `suisha status` | Waiting updates, the schedule, and what the system asks for (a restart, leftover packages) |
| `suisha updates` | List the updates that are waiting |
| `suisha update` | Install every update. `suisha update apt:git` updates only that package |
| `suisha on` | Update automatically: every hour, Suisha looks for updates in every package manager and installs them. `suisha off` stops it |
| `suisha autostart on`, `suisha autostart off` | Check for updates a little after the server starts (on unless turned off). The result is in `suisha status` |
| `suisha schedule set daily 03:00` | Update automatically at other times. Also `weekly sun 03:00` and `every 6h` |
| `suisha list`, `suisha search NAME` | What is installed; search every package manager |
| `suisha install apt:htop snap:btop`, `suisha remove htop` | Install and remove |
| `suisha sources` | apt sources that are turned off, and what they have for this computer. `suisha sources enable` turns the useful ones on again, `suisha sources hide` stops the notice |
| `suisha firmware` | Firmware updates that are waiting. `suisha firmware update` installs them |
| `suisha cleanup` | Remove packages nothing needs any more (`apt autoremove`). `suisha cleanup --auto off` stops doing this after every update |
| `suisha export apps.json`, `suisha setup apps.json` | Save the list of installed apps; install it on another server |
| `suisha history` | What was changed, newest first, including the automatic updates |
| `suisha self-update` | Update Suisha itself |
| `suisha report`, `suisha request` | Report a problem or suggest an improvement: prints a link to a new GitHub issue with the versions filled in |

- A package is written `MANAGER:NAME`, the way `suisha list` and `suisha search` print it.
- Before anything is changed, Suisha shows the commands it is about to run and asks. `--yes` skips the question and `--dry-run` only shows the commands.
- `--json` prints the result as JSON, for scripts. The exit code is 0 when it worked, 1 when it did not, and 2 when the command line could not be understood.
- Messages are in English or Japanese, following the system language.
- `suisha help` lists everything.

On a server nobody is logged in most of the time. `suisha on` and `suisha schedule set …` therefore also keeps your user's timer running while you are logged out (`loginctl enable-linger`), and the result of each run is in `suisha history` and in `journalctl --user -u suisha-auto-update`.

## Install

### macOS

macOS 13 Ventura or later, on Apple silicon or Intel.

**With Homebrew (recommended: Suisha then keeps itself up to date)**

```sh
brew tap moriyama-dev/suisha https://github.com/moriyama-dev/suisha
brew install --cask moriyama-dev/suisha/suisha
```

Homebrew installs [mas](https://github.com/mas-cli/mas) along with Suisha. It is the small tool Suisha reads the Mac App Store with.

**From a downloaded disk image**

Download `suisha-<version>-macos-universal.dmg` from the [Releases](https://github.com/moriyama-dev/suisha/releases) page, open it and drag **Suisha** to **Applications**.

Suisha is not notarized by Apple, so the first time macOS says it cannot check the app. Open **System Settings → Privacy & Security** and click **Open Anyway** next to the message about Suisha. Or run this once in Terminal:

```sh
xattr -dr com.apple.quarantine /Applications/Suisha.app
```

A copy installed this way cannot update itself; Suisha shows a notice with a link to the new version instead. Installing with Homebrew avoids both steps.

To see apps from the Mac App Store, Suisha needs mas. When it is missing, the Home page says so and offers **Install mas**, which runs `brew install mas`.

### Ubuntu

Ubuntu 22.04 or later, x64.

**From the apt repository**

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://moriyama-dev.github.io/suisha/suisha-archive-keyring.gpg | sudo tee /etc/apt/keyrings/suisha-archive-keyring.gpg > /dev/null
echo "deb [arch=amd64 signed-by=/etc/apt/keyrings/suisha-archive-keyring.gpg] https://moriyama-dev.github.io/suisha stable main" | sudo tee /etc/apt/sources.list.d/suisha.list > /dev/null
sudo apt update
sudo apt install suisha        # a computer with a desktop: the window and the command
sudo apt install suisha-cli    # a server: only the command, no desktop libraries
```

Install one of the two. `suisha` brings `suisha-cli` with it.

**From downloaded packages**

Download `suisha-cli-<version>-linux-amd64.deb` and, for the window, `suisha-<version>-linux-amd64.deb` from the [Releases](https://github.com/moriyama-dev/suisha/releases) page and run:

```sh
sudo apt install ./suisha-cli-0.6.1-linux-amd64.deb ./suisha-0.6.1-linux-amd64.deb   # with a desktop
sudo apt install ./suisha-cli-0.6.1-linux-amd64.deb                                   # on a server
```

Either way, Suisha is updated from then on: the package adds Suisha's apt repository (`/etc/apt/sources.list.d/suisha.list`) if it is not there yet.
The repository is signed with the key `5E50 CE53 AC3D C290 5D94  3D67 F3A3 49A9 8664 021E`.

## How automatic updates work

Suisha does not stay running in the background. When you turn automatic updates on, it registers a timer with the system:

- **Ubuntu:** a systemd user timer (`~/.config/systemd/user/suisha-auto-update.timer`). If the computer was off at that time, the update runs after you next log in. When the schedule is set from a terminal without a desktop (a server), Suisha also turns on lingering for your user, so the timer runs while nobody is logged in.
- **macOS:** a launchd agent (`~/Library/LaunchAgents/dev.moriyama.suisha.auto-update.plist`). If the Mac was asleep, the update runs after it wakes up. Its output goes to `~/Library/Logs/Suisha/auto-update.log`.

Package servers do not announce new versions, so Suisha checks on a schedule; once an hour is the shortest interval, to keep the load low.

The timer runs `suisha --auto-update`, which updates every package manager you selected, writes the result to the history and shows a notification.
A run in which Homebrew could not reach the internet, and nothing else went wrong, shows no notification: a Mac that wakes up for the timer is often not online yet. The run is in the history, and the next one tries again.
Turning automatic updates off removes the timer.

### The check at startup

This does not keep Suisha running either. It is on from the start, and the switch (or `suisha autostart on|off`) only changes a setting:

- **Ubuntu:** the `suisha-cli` package installs a systemd user timer for every user, `/usr/lib/systemd/user/suisha-startup-check.timer`. It runs `suisha --startup-check` two minutes after systemd starts for your user: when you log in, or when the computer starts if lingering is on (a server where you ran `suisha on`, or `suisha autostart on --linger`). System accounts such as the login screen are left out.
- **macOS:** a launchd agent that runs at login (`~/Library/LaunchAgents/dev.moriyama.suisha.startup-check.plist`). It waits a minute before checking. Its output goes to `~/Library/Logs/Suisha/startup-check.log`.

The check counts the waiting updates, notes the result for `suisha status`, and shows a notification when there are any. With automatic updates on, it runs an automatic update instead. It installs nothing on its own.

Mac App Store apps are not part of Suisha's automatic updates: the App Store updates them by itself when **Automatic Updates** is turned on in its settings.

### Passwords on macOS

Homebrew needs no administrator password for most apps. It needs one for casks that run an installer, and for apps in `/Applications` that belong to another user (often `root`, when the app was first installed some other way). When you update or install such an app from the window, macOS shows a password dialog from Suisha (Homebrew asks through `sudo -A`). The password goes straight to `sudo`; Suisha does not keep it.

Scheduled updates never ask. They leave such apps out, update everything else, and tell you once, in a notification and in the history, which apps are waiting. Update those from the window.

### Letting Suisha update apps on macOS

macOS does not let one app change another unless you allow it. For an app that belongs to another user, Homebrew cannot work around that, and the update stops with "does not have App Management permissions". Suisha then explains what happened and shows **Open System Settings**. In **System Settings → Privacy & Security → App Management**, turn Suisha on (macOS may ask to quit and reopen Suisha), then update again.

macOS ties this permission to the app's signature. From 0.8.1, every release of Suisha is signed with the same certificate, so the permission stays when Suisha is updated. Up to 0.8.0 each version had a signature of its own and macOS turned the permission off again at every update; after updating to 0.8.1, turn it on once more. The certificate is self-signed and is in this repository ([packaging/macos/signing-cert.pem](packaging/macos/signing-cert.pem), SHA-1 `B39F 8D04 C99E A8FA 353F  4E46 F1AA DB35 2A97 5B20`). It keeps Suisha the same app from one version to the next; it is not Apple's notarization.

An app can come from the App Store while Homebrew also has it as a cask, for example when it was installed with Homebrew first and from the App Store later. Homebrew keeps listing it as outdated. Suisha marks such an app **App Store copy** in the update list. Updating it from Suisha replaces the App Store's copy with Homebrew's, and needs both the administrator password and the App Management permission.

`mas` needs administrator rights to install and update App Store apps and asks for the password in a terminal, which a window cannot answer. So Suisha leaves installing and updating to the App Store itself: **Open in App Store** opens the app's page and **Open App Store** opens the Updates page.

### What Suisha leaves to macOS

Two kinds of updates are installed by macOS, not by Suisha:

- **macOS itself**, Safari and the command line tools. Suisha lists what Software Update has waiting (`softwareupdate --list`) and opens **System Settings → General → Software Update** for you.
- **App Store apps.** Suisha lists them and their updates, and opens the App Store's Updates page.

Both can install on their own: **Install macOS updates** under **Automatic Updates** in Software Update, and **Automatic Updates** in the App Store's settings. When either is turned off, the Home page says so.

### Apps that update themselves (macOS)

Some Homebrew casks, such as Zoom, update themselves, and Homebrew leaves their updates to the app. For those that are a single app, Homebrew still steps in when the app on your Mac is older than the cask. For those that come as an installer, it does not.

To have Suisha update these too, turn on **Update them with Homebrew too** in **Settings**, or run `suisha greedy on`. Suisha then passes `--greedy-auto-updates` to Homebrew. An app that has already updated itself may be downloaded again, and installers ask for an administrator password, so scheduled updates leave those out.

### Passwords on Ubuntu

apt and snap need administrator rights. The window asks for them through the standard system password dialog (polkit), and the `suisha` command through `sudo` in the terminal. Run as root, the command asks nothing.

- **When you install, remove or update by hand**, the system asks for your password. It is remembered for a few minutes.
- **For automatic updates**, nobody is there to type a password. When you turn automatic updates on (or press **Register password** on the home page), Suisha asks for your password once and lets your user run one fixed helper, `/usr/lib/suisha/suisha-auto-update`, without a password. That helper only runs `apt-get update`, `apt-get upgrade`, `apt-get autoremove` and `snap refresh`; its one option, `--keep-unneeded`, leaves out `apt-get autoremove`. Nothing else becomes password-free.
  - From the window, this is a polkit rule.
  - From the command, it is one line in `/etc/sudoers.d/suisha-auto-update-<your user id>`, checked with `visudo` before it is put in place.
- Turning automatic updates off asks for your password once more and removes the permission. Removing Suisha removes it too.

Flatpak and Homebrew work without administrator rights.

### Sources an upgrade of Ubuntu turned off

Suisha reads the files in `/etc/apt/sources.list.d` and shows a notice when a source there is turned off and there are apps on the computer that no active source offers. That much needs no connection.

- **Check for updates there** (or `suisha sources`) asks each of those sources what it has for your version of Ubuntu. Nothing on the computer changes. Suisha connects to them only when you ask for this.
- **Turn on** (or `suisha sources enable`) turns a source on again, set to the version of Ubuntu you have now, and reads its package list. It asks for your password every time. If apt cannot read the source, Suisha puts the file back as it was. A copy of every file it changes is kept in `/var/backups/suisha`. The updates themselves then appear on **Home** like all others.
- A source that has nothing for your version of Ubuntu yet stays off.
- Apps that no source offers, such as a `.deb` you downloaded, are listed as well, because apt never updates those.

Automatic updates never turn a source on. **Don't show again** (or `suisha sources hide`) stops the notice for the sources that are off now.

### Firmware updates

Suisha shows what fwupd, which comes with Ubuntu, already knows; fwupd refreshes its own list. Installing firmware can need a restart, and one that is interrupted can leave a device unusable. So it always takes a click and a confirmation, and Suisha never restarts the computer for it. Keep the computer plugged in, and if its disk is encrypted, have the recovery key at hand.

## Updating Suisha itself

- **With everything else.** On Ubuntu, Suisha is an apt package from its own repository, so "Update all", automatic updates and a plain `sudo apt upgrade` all update it. On macOS, Suisha is a Homebrew cask, so "Update all", automatic updates and `brew upgrade` update it.
- **From the button in the top right corner.** It shows Suisha's version and turns into a notice when a new version is out. **Update Suisha now** installs it, and **Restart Suisha** starts the new version. In a terminal, `suisha self-update` does the same.
- **Automatically.** Turn on **Update Suisha automatically** in that same place, or run `suisha self-update --auto on`. Once a day the system runs `suisha --self-update`.
  - On Ubuntu, a systemd user timer does this. Turning it on asks for your password once and lets your user run one fixed helper, `/usr/lib/suisha/suisha-self-update`, without a password. That helper takes no arguments and only refreshes Suisha's own apt source and upgrades the `suisha-cli` and `suisha` packages.
  - On macOS, a launchd agent runs `brew upgrade --cask moriyama-dev/suisha/suisha`. No password is needed. This needs Suisha installed with Homebrew.

![The button in the top right corner, with a new version of Suisha available](docs/suisha-update.png)

To know about new versions, the window asks GitHub for Suisha's latest release when it starts and every 6 hours while it is open; the command asks only when you run `suisha self-update`. Only the public release information is requested; nothing about you or your computer is sent.

## Reporting a problem

When an install, removal or update fails, the message at the bottom of the window has two buttons. Failed entries in the history have them too.

- **Report on GitHub** opens a new issue with the output filled in. You need a GitHub account, and the issue is public.
- **Report without an account** shows you the report, lets you change or shorten it, and sends it when you press **Send**. Add an email address if you would like an answer.

Before anything is shown or sent, Suisha replaces your home folder with `~` and your user name with `<user>`. A report holds what was being done, the end of the command's output, the Suisha version, the system (macOS or Linux), the package managers found, the language and the time. Nothing else.

A report sent without an account goes to `https://suisha-report.takumi.ca/report`, a small script whose source is in [`server/report/`](server/report/). It files the report in a private issue list that only the developer reads. It keeps no copy and does not store your address.

**Report a problem** and **Send a request** in the sidebar open a GitHub issue, for anything that is not a failed operation.

## The saved app list

**Set up → Save list…** in the window, or `suisha export apps.json` in a terminal, writes a JSON file like this:

```json
{
  "format": "suisha-setup",
  "version": 1,
  "os": "linux",
  "exportedAt": "2026-11-20T02:20:07Z",
  "packages": [
    { "manager": "apt", "id": "git" },
    { "manager": "snap", "id": "code", "classic": true },
    { "manager": "flatpak", "id": "org.gimp.GIMP", "name": "GNU Image Manipulation Program", "origin": "flathub", "scope": "system" }
  ]
}
```

It contains package names only: no settings, files or personal data.
Lists are for moving between computers with the same system: a list saved on macOS (`"os": "macos"`, with `brew`, `brew-cask` and `mas` entries) opens on another Mac, and a list saved on Ubuntu opens on another Ubuntu computer.
On a Mac, App Store apps from a list are opened in the App Store, one page each, to be installed there.
In a terminal, `suisha setup apps.json` shows what the list has and this computer lacks, and installs it.

## Build from source

The code is one Cargo workspace:

| | |
|---|---|
| `crates/core` | Reading and driving the package managers, the schedule, the history and the settings |
| `crates/cli` | The `suisha` command |
| `src-tauri`, `src` | The window (Tauri and Svelte) |
| `packaging/linux` | The root helpers, the polkit policy and the package scripts |

The command needs only Rust (stable):

```sh
git clone https://github.com/moriyama-dev/suisha.git
cd suisha
cargo run -p suisha-cli -- status                  # run the command
cargo build --release -p suisha-cli                # build it
scripts/build-cli-deb.sh                           # Ubuntu: build the suisha-cli .deb
```

For the window you also need Node.js 22 and, on Ubuntu, the WebKitGTK development files:

```sh
sudo apt install libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev libxdo-dev build-essential
```

On macOS, the Xcode Command Line Tools (`xcode-select --install`).

```sh
npm ci
npm run tauri dev                                  # run in development mode
npm run tauri build                                # Ubuntu: build the .deb
npm run tauri build -- --bundles app,dmg           # macOS: build the app and the disk image
```

Tests:

```sh
npm run check                  # type-check the interface
cargo test --workspace         # parsers, scheduling (systemd and launchd), setup files, the command line, input checks
node --test server/report/worker.test.js   # the script that receives reports sent without an account
```

Suisha is built with [Tauri](https://tauri.app/) (Rust) and [Svelte](https://svelte.dev/).
All package manager commands run on the Rust side, without a shell, and package names are checked before they are passed on.

## License

[MIT](LICENSE)
