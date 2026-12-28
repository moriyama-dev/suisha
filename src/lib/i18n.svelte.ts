// English is the base language; Japanese is added on top.

const en = {
  'nav.updates': 'Home',
  'nav.installed': 'Installed',
  'nav.search': 'Search',
  'nav.setup': 'Set up',
  'nav.history': 'History',
  'nav.settings': 'Settings',
  'nav.report': 'Report a problem',
  'nav.request': 'Send a request',
  'nav.github': 'GitHub',
  'nav.language': 'Language',
  'nav.languageAuto': 'Automatic',

  'common.loading': 'Loading…',
  'common.retry': 'Try again',
  'common.cancel': 'Cancel',
  'common.save': 'Save',
  'common.close': 'Close',
  'common.busy': 'Another change is still running. Wait for it to finish.',
  'common.noManagers':
    'No supported package manager was found. Suisha works with apt, snap, Flatpak and Homebrew.',
  'common.error': 'Could not read from {manager}: {message}',
  'common.viewFailed':
    'This screen could not be shown because of an error in Suisha. Try again, or report the problem so it can be fixed.',

  'updates.title': 'Home',
  'updates.check': 'Check again',
  'updates.checking': 'Checking for updates…',
  'updates.count': '{n} updates available',
  'updates.countOne': '1 update available',
  'updates.none': 'Everything is up to date.',
  'updates.updateAll': 'Update all',
  'updates.update': 'Update',
  'updates.listTitle': 'Waiting updates',
  'updates.heldTitle': 'Waiting for Ubuntu ({n})',
  'updates.heldText':
    'Ubuntu sends some updates to computers a little at a time (phased updates), and apt installs them when this computer’s turn comes. You do not need to do anything. “Kept back” means apt needs to change other packages first.',
  'updates.held.phased': 'Phased',
  'updates.held.kept-back': 'Kept back',
  'updates.appStore': 'App Store copy',
  'updates.appStoreNote':
    'The copy of an app marked “App Store copy” on this Mac comes from the App Store. Updating it here replaces it with the copy from Homebrew. macOS asks for an administrator password, and Suisha must be turned on in System Settings → Privacy & Security → App Management first. Automatic updates leave these apps out, because nobody is there to type the password.',
  'updates.checkedAt': 'Checked at {time}',
  'updates.updateSelected': 'Update selected ({n})',
  'updates.aptNote':
    'apt checks the package lists the system last downloaded. "Update all" downloads fresh lists first.',

  'auto.title': 'Automatic updates',
  'auto.on': 'On',
  'auto.off': 'Off',
  'auto.summaryDaily': 'Every day at {time}',
  'auto.summaryWeekly': 'Every {day} at {time}',
  'auto.summaryOff': 'Suisha does not update anything on its own.',
  'auto.change': 'Change schedule and apps',
  'auto.turnOn': 'Turn on',
  'auto.enabledLabel': 'Update automatically',
  'settings.title': 'Settings',
  'cleanup.title': 'Clean up after updating',
  'cleanup.label': 'Remove packages that are no longer needed (apt autoremove)',
  'cleanup.text':
    'After every update, Suisha also removes the apt packages that were installed for others and are no longer used, such as old kernels. This is on from the start.',
  'cleanup.onDone': 'Unneeded packages are now removed after every update.',
  'cleanup.offDone': 'Updates now leave unneeded packages in place. The home page still lists them so that you can remove them.',
  'casks.title': 'Apps that update themselves',
  'casks.label': 'Update them with Homebrew too (--greedy-auto-updates)',
  'casks.text':
    'Some apps installed with Homebrew, such as Zoom, update themselves, and Homebrew normally leaves their updates to the app. Turn this on to have Suisha update them too. An app that has already updated itself may be downloaded again. Apps that come as an installer ask for an administrator password, so automatic updates leave those out.',
  'casks.onDone': 'Apps that update themselves are now updated too.',
  'casks.offDone': 'Apps that update themselves are left to do so again.',
  'auto.frequency': 'How often',
  'auto.daily': 'Every day',
  'auto.weekly': 'Once a week',
  'auto.day': 'Day',
  'auto.time': 'Time',
  'auto.what': 'What to update',
  'auto.notify': 'Show a notification when updates are installed or fail',
  'auto.explainLinux':
    'A system timer starts Suisha at that time, even when the window is closed. If the computer was off, it runs after the next login.',
  'auto.adminLinux':
    'To update apt and snap without anyone typing a password, Suisha asks for your password once when you turn this on. The permission covers only Suisha’s “update everything” helper.',
  'auto.adminAllowed': 'Password registered: apt and snap are updated automatically too.',
  'auto.saved': 'Automatic updates saved.',
  'auto.noHelpers':
    'apt and snap will not be updated automatically: install Suisha from its .deb package to enable this.',
  'auto.accessCancelled':
    'The password was not entered, so apt and snap will not be updated automatically. The other package managers will.',
  'auto.accessFailed': 'Could not allow password-less updates for apt and snap: {message}',
  'auto.lastRun': 'Last run: {time}',
  'auto.everyHour': 'Every hour',
  'auto.everyHours': 'Every {n} hours',
  'auto.hoursNote':
    'Package servers do not announce new versions, so Suisha checks on a schedule. Once an hour is the shortest interval, to keep the load on you and on the servers low.',
  'auto.next': 'Next: {time}',
  'auto.heroOff': 'Turn this on and Suisha keeps everything up to date by itself, even when its window is closed.',
  'auto.adminTitleNeeded': 'apt and snap need your password once',
  'auto.adminNeededText':
    'Until it is registered, automatic updates skip apt and snap. Suisha asks only once, and the permission covers only its “update everything” helper.',
  'auto.adminRegister': 'Register password',
  'auto.adminRegistered': 'Password registered. apt and snap are now updated automatically too.',
  'auto.saveWithPassword': 'Save and register password',
  'auto.passwordNext':
    'When you press the button below, the system asks for your password. Enter it so that apt and snap can be updated automatically.',
  'auto.sidebar': 'Automatic updates',
  'auto.closeOk': 'You can close this window. Suisha still updates in the background at these times.',
  'startup.title': 'Check for updates when the computer starts',
  'startup.text':
    'A minute or two after you log in, Suisha checks for updates and shows a notification when some are waiting. It does not stay running.',
  'startup.textAuto':
    'A minute or two after you log in, Suisha runs an automatic update. It does not stay running.',
  'startup.new': 'This is on from the start. Turn it off here if you do not want it.',
  'startup.ok': 'OK',
  'startup.newHome': 'Checking for updates when the computer starts is on from the start. You can turn it off in Settings.',
  'startup.onDone': 'Suisha now checks for updates when the computer starts.',
  'startup.offDone': 'Suisha no longer checks for updates when the computer starts.',

  'installed.title': 'Installed',
  'installed.filter': 'Filter by name',
  'installed.allManagers': 'All',
  'installed.count': '{n} apps',
  'installed.remove': 'Remove',
  'installed.confirmRemove': 'Remove?',
  'installed.note':
    'Shows what you installed yourself. Libraries pulled in as dependencies and support snaps are left out.',
  'installed.empty': 'Nothing here.',

  'search.title': 'Search',
  'search.placeholder': 'App name, for example firefox',
  'search.button': 'Search',
  'search.searching': 'Searching…',
  'search.none': 'Nothing found for “{q}”.',
  'search.install': 'Install',
  'search.installed': 'Installed',
  'search.hint': 'Suisha searches every package manager on this computer at once.',

  'setup.title': 'Set up',
  'setup.exportTitle': 'Save this computer’s apps',
  'setup.exportText':
    'Write the list of apps you installed to a file. Use it later to set up a new or reinstalled computer with the same operating system.',
  'setup.exportButton': 'Save list…',
  'setup.exported': 'Saved {n} apps to {path}.',
  'setup.importTitle': 'Set up from a saved list',
  'setup.importText':
    'Open a list saved by Suisha. Apps that are missing on this computer are installed in one go.',
  'setup.importButton': 'Open list…',
  'setup.fileFrom': 'List saved on {date}',
  'setup.selectMissing': 'Select all missing',
  'setup.selectNone': 'Select none',
  'setup.install': 'Install {n} apps',
  'setup.statusMissing': 'Not installed',
  'setup.statusInstalled': 'Already installed',
  'setup.statusUnavailable': '{manager} is not available here',
  'setup.statusInvalid': 'Invalid name',
  'setup.allPresent': 'Every app on the list is already installed.',
  'setup.tooLarge': 'The file is too large to be a Suisha list.',
  'setup.notASetupFile': 'This file is not a list saved by Suisha.',
  'setup.newerVersion': 'This list was saved by a newer version of Suisha. Update Suisha and try again.',
  'setup.otherOs':
    'This list was saved on {os}. Suisha opens only lists saved on the same kind of system, because the apps come from different places.',
  'setup.fileFilter': 'Suisha list',

  'history.title': 'History',
  'history.empty': 'Nothing has been changed yet.',
  'history.scheduled': 'Automatic',
  'history.manual': 'Manual',
  'history.ok': 'Done',
  'history.failed': 'Failed',
  'history.cancelled': 'Cancelled',
  'history.skipped': 'Skipped',
  'history.all': 'everything',
  'history.keep': 'Keep history for',
  'history.keepNone': 'Do not keep',
  'history.keepDays': '{n} days',
  'history.keepForever': 'Forever',
  'history.keepCustom': 'Other…',
  'history.keepCustomDays': 'Days (1 to {max})',
  'history.keepNote': 'Older entries are deleted automatically.',
  'history.keepNoneNote': 'Suisha writes no history. Failed automatic updates still show a notification.',
  'history.keepConfirm': 'This deletes {n} of the entries below. It cannot be undone.',
  'history.keepConfirmButton': 'Delete and change',
  'history.more': 'Show more',
  'history.adminSkipped':
    'apt and snap were skipped: they are not allowed to update without a password. Turn automatic updates off and on again, and enter your password when asked.',
  'action.install': 'Install',
  'action.remove': 'Remove',
  'action.update': 'Update',
  'action.update-all': 'Update all',

  'self.title': 'Suisha itself',
  'self.available': 'Suisha {v} is available',
  'self.upToDate': 'Suisha {v} is the latest version.',
  'self.current': 'You are using {v}.',
  'self.unknown': 'Could not check for a new version. Suisha tries again later.',
  'self.viaApt':
    'Suisha is also updated together with your other packages, by “Update all” and by automatic updates.',
  'self.updateNow': 'Update Suisha now',
  'self.updating': 'Updating Suisha',
  'self.updated': 'Suisha {v} is installed. Restart to start using it.',
  'self.restart': 'Restart Suisha',
  'self.check': 'Check now',
  'self.auto': 'Update Suisha automatically',
  'self.autoText':
    'Once a day, Suisha installs its own new version in the background. Turning this on asks for your password once; the permission covers only the helper that updates Suisha.',
  'self.autoOn': 'Suisha now updates itself once a day.',
  'self.autoCancelled': 'The password was not entered, so Suisha will not update itself automatically.',
  'self.manual':
    'This copy was not installed from the Suisha package, so it cannot update itself. Install the .deb package from the download page.',
  'self.download': 'Open the download page',
  'self.notes': 'What’s new',
  'self.button': 'Suisha {v}',

  'system.restartTitle': 'Restart to finish updating',
  'system.restartText': 'Ubuntu asks for a restart to finish installing these updates: {list}',
  'system.restartTextPlain': 'Ubuntu asks for a restart to finish installing updates.',
  'system.unneededTitle': '{n} packages are no longer needed',
  'system.unneededOne': '1 package is no longer needed',
  'system.unneededText':
    'They were installed for other packages that no longer use them (old kernels, for example): {list}',
  'system.cleanUp': 'Remove them',
  'system.flathubTitle': 'Flatpak has no app catalogue yet',
  'system.flathubText':
    'Flatpak is installed, but Flathub, where most Flatpak apps come from, is not set up. Adding it needs no password.',
  'system.addFlathub': 'Add Flathub',
  'system.more': 'and {n} more',
  'system.osTitle': '{n} macOS updates are waiting',
  'system.osOne': '1 macOS update is waiting',
  'system.osText': '{list}. macOS installs these itself; open Software Update to install them.',
  'system.osRestart': 'Installing them restarts the Mac.',
  'system.openSoftwareUpdate': 'Open Software Update',
  'system.osAutoTitle': 'macOS is set not to install its own updates automatically',
  'system.osAutoText':
    'Suisha cannot install updates to macOS itself. To have macOS install them on its own, open Software Update, choose Automatic Updates, and turn on “Install macOS updates”.',
  'system.storeAutoTitle': 'The App Store is set not to update apps automatically',
  'system.storeAutoText':
    'Suisha shows the updates for App Store apps and leaves installing them to the App Store. To have them installed on their own, open the App Store, choose App Store → Settings… in the menu bar, and turn on Automatic Updates.',
  'system.openAppStore': 'Open App Store',
  'system.masTitle': '{n} App Store apps are not listed',
  'system.masOne': '1 App Store app is not listed',
  'system.masText':
    '{list}. Suisha reads the App Store through a small tool called mas, which is not installed yet. Install it to see these apps and their updates here.',
  'system.installMas': 'Install mas',
  'action.clean-up': 'Remove unneeded packages',
  'action.add-flathub': 'Add Flathub',

  'sources.title': 'Some apps may no longer get updates',
  'sources.text':
    '{n} apt sources are turned off. An upgrade of Ubuntu does that to every source that is not its own. Apps from them stay at the version they have, and apt reports nothing.',
  'sources.textOne':
    'One apt source is turned off. An upgrade of Ubuntu does that to every source that is not its own. Apps from it stay at the version they have, and apt reports nothing.',
  'sources.check': 'Check for updates there',
  'sources.enable': 'Turn on',
  'sources.enableAll': 'Turn on {n} sources',
  'sources.hide': 'Don’t show again',
  'sources.state.updates': 'Has updates for apps on this computer',
  'sources.state.current': 'Apps on this computer come from here; nothing newer yet',
  'sources.state.unused': 'Nothing on this computer comes from here',
  'sources.state.not-ready': 'Has nothing for this version of Ubuntu yet',
  'sources.state.failed': 'Could not be read',
  'sources.without':
    'No source offers these, so apt does not update them. They came from a downloaded file, or are left over from an older Ubuntu: {list}',
  'action.enable-sources': 'Turn on sources',

  'firmware.title': '{n} firmware updates are waiting',
  'firmware.one': '1 firmware update is waiting',
  'firmware.text': 'Not part of “Update all” or of automatic updates. Install them one at a time, when a restart suits you.',
  'firmware.needsRestart': 'Needs a restart',
  'firmware.update': 'Update…',
  'firmware.confirm':
    'Update {name}? Keep the computer plugged in and switched on until this is done. If the disk is encrypted, have its recovery key at hand: new system firmware can make the computer ask for it.',
  'firmware.confirmButton': 'Update now',
  'firmware.restartText': 'The new firmware of these devices starts with the next restart: {list}',
  'action.update-firmware': 'Update firmware',

  'op.running': 'Working…',
  'op.done': 'Finished.',
  'op.failed': 'Finished with problems. See the details below.',
  'op.cancelled': 'Cancelled: the password was not entered.',
  'op.showLog': 'Show details',
  'op.hideLog': 'Hide details',
  'op.password': 'If the system asks for your password, enter it to continue.',

  'hint.app-management':
    'macOS did not let Suisha change this app. In System Settings → Privacy & Security → App Management, turn Suisha on, then update again. macOS may ask to quit and reopen Suisha first.',
  'hint.needs-password':
    'This update needs an administrator password, so it cannot run on its own. Update it from the Home page: Suisha then asks for the password.',
  'hint.offline':
    'This computer was not connected to the internet. Nothing was changed, and the next automatic update tries again.',
  'hint.openSettings': 'Open System Settings',
  'history.caskNeedsPassword':
    'Updating these apps needs an administrator password, so automatic updates leave them out. Update them from the Home page.',

  'report.lead': 'Tell the developer about this:',
  'report.github': 'Report on GitHub',
  'report.githubTitle': 'Opens a new issue with these details filled in. Needs a GitHub account.',
  'report.direct': 'Report without an account',
  'report.directTitle': 'Sends these details straight to the developer. No account is needed.',
  'report.dialogTitle': 'Send this report to the developer',
  'report.dialogText':
    'What you see here is everything that is sent. Your home folder and user name are already replaced; delete any line you would rather not send. Nothing is sent until you press Send.',
  'report.details': 'Details',
  'report.note': 'Anything to add? (optional)',
  'report.notePlaceholder': 'What were you doing? What did you expect to happen?',
  'report.contact': 'Email address, if you would like an answer (optional)',
  'report.contactNote': 'Without it, the developer cannot write back to you.',
  'report.send': 'Send',
  'report.sending': 'Sending…',
  'report.sent': 'Sent. Thank you. Reference number: {id}',
  'report.sentNoId': 'Sent. Thank you.',
  'report.offline': 'The report could not be sent. Check the internet connection and try again.',
  'report.tooMany': 'Too many reports arrived in a short time. Try again in a few minutes.',
  'report.failed': 'The report could not be sent ({message}). Try again later, or report on GitHub.',
  'report.empty': 'There is nothing to send.',

  'common.noManagersMac':
    'No supported package manager was found. Suisha works with Homebrew (install it from brew.sh) and, through the mas tool, the Mac App Store.',
  'auto.explainMac':
    'macOS starts Suisha at that time, even when the window is closed. If the Mac was asleep, it runs after it wakes up.',
  'auto.masNote':
    'Mac App Store apps are not included: the App Store updates them by itself when “Automatic Updates” is on in its settings.',
  'installed.noteMac':
    'Shows what you installed yourself. Formulae pulled in as dependencies are left out.',
  'installed.masRemove': 'Remove App Store apps from Finder or Launchpad.',
  'installed.masRemoveShort': 'Remove in Finder',
  'search.openAppStore': 'Open in App Store',
  'search.masNote': 'App Store apps are installed in the App Store: the button opens the app’s page there.',
  'updates.openAppStore': 'Open App Store',
  'updates.masNote':
    'Mac App Store apps are updated in the App Store. The button opens its Updates page; “Update all” opens it too.',
  'self.viaBrew':
    'Suisha is a Homebrew cask, so it is also updated together with your other apps, by “Update all” and by automatic updates.',
  'self.autoTextMac':
    'Once a day, Homebrew installs Suisha’s new version in the background. No password is needed.',
  'self.manualMac':
    'This copy was not installed with Homebrew, so it cannot update itself. Download the new disk image, or install Suisha with Homebrew to keep it up to date.',
  'self.noBrew': 'Install Suisha with Homebrew to let it update itself.',
  'os.macos': 'macOS',
  'os.linux': 'Linux',

  'day.0': 'Sunday',
  'day.1': 'Monday',
  'day.2': 'Tuesday',
  'day.3': 'Wednesday',
  'day.4': 'Thursday',
  'day.5': 'Friday',
  'day.6': 'Saturday',
} as const;

export type Key = keyof typeof en;

const ja: Record<Key, string> = {
  'nav.updates': 'ホーム',
  'nav.installed': 'インストール済み',
  'nav.search': '検索',
  'nav.setup': 'セットアップ',
  'nav.history': '記録',
  'nav.settings': '設定',
  'nav.report': '問題を報告',
  'nav.request': '要望を伝える',
  'nav.github': 'GitHub',
  'nav.language': '言語',
  'nav.languageAuto': '自動',

  'common.loading': '読み込み中…',
  'common.retry': 'もう一度',
  'common.cancel': 'キャンセル',
  'common.save': '保存',
  'common.close': '閉じる',
  'common.busy': 'ほかの処理がまだ動いています。終わるまでお待ちください。',
  'common.noManagers': '対応しているパッケージマネージャーが見つかりません。Suisha が扱えるのは apt、snap、Flatpak、Homebrew です。',
  'common.error': '{manager} から読み取れませんでした：{message}',
  'common.viewFailed':
    'Suisha の不具合で、この画面を表示できませんでした。「もう一度」を押すか、直せるように問題を報告してください。',

  'updates.title': 'ホーム',
  'updates.check': 'もう一度確認',
  'updates.checking': '更新を確認しています…',
  'updates.count': '{n} 件の更新があります',
  'updates.countOne': '1 件の更新があります',
  'updates.none': 'すべて最新です。',
  'updates.updateAll': 'すべて更新',
  'updates.update': '更新',
  'updates.listTitle': '待っている更新',
  'updates.heldTitle': 'Ubuntu の配信待ち（{n} 件）',
  'updates.heldText':
    'Ubuntu は一部の更新を、少しずつ順番に配っています（段階的な配信）。このコンピューターの番が来たら、apt が自動で入れるので、何もしなくて大丈夫です。「保留中」は、ほかのパッケージを先に変える必要があるため、apt が後回しにしているものです。',
  'updates.held.phased': '段階的に配信中',
  'updates.held.kept-back': '保留中',
  'updates.appStore': 'App Store 版',
  'updates.appStoreNote':
    '「App Store 版」と付いたアプリは、この Mac に今あるのが App Store 版です。ここで更新すると、Homebrew の版に入れ替わります。更新のときに管理者のパスワードを聞かれます。先に「システム設定 → プライバシーとセキュリティ → アプリ管理」で Suisha をオンにしておいてください。パスワードを入力できない自動更新では、このアプリを飛ばします。',
  'updates.checkedAt': '{time} に確認',
  'updates.updateSelected': '選んだものを更新（{n}）',
  'updates.aptNote':
    'apt は、システムが最後に取得したパッケージ一覧をもとに確認しています。「すべて更新」では、先に最新の一覧を取得します。',

  'auto.title': '自動更新',
  'auto.on': 'オン',
  'auto.off': 'オフ',
  'auto.summaryDaily': '毎日 {time}',
  'auto.summaryWeekly': '毎週{day} {time}',
  'auto.summaryOff': 'Suisha が自分で更新することはありません。',
  'auto.change': '頻度と対象を変更',
  'auto.turnOn': 'オンにする',
  'auto.enabledLabel': '自動で更新する',
  'settings.title': '設定',
  'cleanup.title': '更新のあとの後片付け',
  'cleanup.label': '不要になったパッケージを削除する（apt autoremove）',
  'cleanup.text':
    '更新のたびに、ほかのパッケージのために入ったものの、もう使われていない apt のパッケージ（古いカーネルなど）も削除します。最初からオンです。',
  'cleanup.onDone': 'これから、更新のたびに不要になったパッケージも削除します。',
  'cleanup.offDone': '更新では、不要になったパッケージを削除しなくなりました。ホームの画面に一覧が出るので、そこから削除できます。',
  'casks.title': '自分で更新するアプリ',
  'casks.label': 'Homebrew でも更新する（--greedy-auto-updates）',
  'casks.text':
    'Homebrew で入れたアプリの中には、Zoom のように自分で更新するものがあり、Homebrew はふつう、その更新をアプリに任せます。オンにすると、Suisha がそれらも更新します。すでに自分で更新を済ませたアプリを、もう一度ダウンロードすることがあります。インストーラーで入るアプリは管理者のパスワードを聞くので、自動更新では飛ばします。',
  'casks.onDone': 'これから、自分で更新するアプリも更新します。',
  'casks.offDone': '自分で更新するアプリは、アプリ自身の更新に任せます。',
  'auto.frequency': '頻度',
  'auto.daily': '毎日',
  'auto.weekly': '週に1回',
  'auto.day': '曜日',
  'auto.time': '時刻',
  'auto.what': '更新するもの',
  'auto.notify': '更新したとき・失敗したときに通知する',
  'auto.explainLinux':
    'その時刻になると、システムのタイマーが Suisha を起動します。画面を閉じていても動きます。電源が切れていたときは、次にログインしたあとで動きます。',
  'auto.adminLinux':
    'apt と snap をパスワードの入力なしで更新できるように、オンにするときに1回だけパスワードを聞きます。許可されるのは Suisha の「すべて更新」の処理だけです。',
  'auto.adminAllowed': 'パスワード登録済み：apt と snap も自動で更新されます。',
  'auto.saved': '自動更新の設定を保存しました。',
  'auto.noHelpers':
    'apt と snap は自動では更新されません。使うには、Suisha を .deb パッケージから入れてください。',
  'auto.accessCancelled':
    'パスワードが入力されなかったため、apt と snap は自動では更新されません。ほかのパッケージマネージャーは自動で更新されます。',
  'auto.accessFailed': 'apt と snap をパスワードなしで更新する許可を設定できませんでした：{message}',
  'auto.lastRun': '前回：{time}',
  'auto.everyHour': '1 時間ごと',
  'auto.everyHours': '{n} 時間ごと',
  'auto.hoursNote':
    'パッケージの配信元は、新しい版が出たことを知らせてくれません。そのため Suisha は決まった間隔で確認します。このコンピューターと配信元の負担を抑えるため、いちばん短い間隔は 1 時間です。',
  'auto.next': '次回：{time}',
  'auto.heroOff': 'オンにすると、画面を閉じていても、Suisha がすべてを自動で最新に保ちます。',
  'auto.adminTitleNeeded': 'apt と snap には、パスワードの登録が1回だけ必要です',
  'auto.adminNeededText':
    '登録するまで、自動更新では apt と snap を飛ばします。パスワードを聞くのは1回だけで、許可されるのは Suisha の「すべて更新」の処理だけです。',
  'auto.adminRegister': 'パスワードを登録',
  'auto.adminRegistered': 'パスワードを登録しました。これで apt と snap も自動で更新されます。',
  'auto.saveWithPassword': '保存してパスワードを登録',
  'auto.passwordNext':
    '下のボタンを押すと、パスワードの入力画面が出ます。apt と snap を自動で更新できるように、入力してください。',
  'auto.sidebar': '自動更新',
  'auto.closeOk': 'この画面は閉じてかまいません。閉じていても、決めた時刻に Suisha が裏で更新します。',
  'startup.title': '起動時に更新を確認する',
  'startup.text':
    'ログインの1〜2分後に Suisha が更新を確認し、更新があれば通知でお知らせします。常駐はしません。',
  'startup.textAuto': 'ログインの1〜2分後に、Suisha が自動更新を1回実行します。常駐はしません。',
  'startup.new': '最初からオンになっています。不要なときは、ここでオフにしてください。',
  'startup.ok': 'OK',
  'startup.newHome': '起動時の更新の確認は、最初からオンになっています。不要なときは「設定」でオフにできます。',
  'startup.onDone': 'これから Suisha は、起動時に更新を確認します。',
  'startup.offDone': 'Suisha は起動時に更新を確認しなくなりました。',

  'installed.title': 'インストール済み',
  'installed.filter': '名前で絞り込む',
  'installed.allManagers': 'すべて',
  'installed.count': '{n} 件',
  'installed.remove': '削除',
  'installed.confirmRemove': '削除する？',
  'installed.note':
    '自分で入れたものだけを表示しています。依存関係で入ったライブラリや、snap の土台になるパッケージは表示していません。',
  'installed.empty': '何もありません。',

  'search.title': '検索',
  'search.placeholder': 'アプリの名前（例：firefox）',
  'search.button': '検索',
  'search.searching': '検索しています…',
  'search.none': '「{q}」に一致するものはありませんでした。',
  'search.install': 'インストール',
  'search.installed': 'インストール済み',
  'search.hint': 'このコンピューターにあるパッケージマネージャーをまとめて検索します。',

  'setup.title': 'セットアップ',
  'setup.exportTitle': 'このコンピューターのアプリを保存',
  'setup.exportText':
    '自分で入れたアプリの一覧をファイルに書き出します。同じ OS の新しいコンピューターや、入れ直したコンピューターのセットアップに使えます。',
  'setup.exportButton': '一覧を保存…',
  'setup.exported': '{n} 件のアプリを {path} に保存しました。',
  'setup.importTitle': '保存した一覧からセットアップ',
  'setup.importText':
    'Suisha で保存した一覧を開きます。このコンピューターに入っていないアプリを、まとめてインストールします。',
  'setup.importButton': '一覧を開く…',
  'setup.fileFrom': '{date} に保存した一覧',
  'setup.selectMissing': '未インストールをすべて選ぶ',
  'setup.selectNone': '選択を外す',
  'setup.install': '{n} 件をインストール',
  'setup.statusMissing': '未インストール',
  'setup.statusInstalled': 'インストール済み',
  'setup.statusUnavailable': 'ここには {manager} がありません',
  'setup.statusInvalid': '名前が正しくありません',
  'setup.allPresent': '一覧のアプリはすべてインストール済みです。',
  'setup.tooLarge': 'ファイルが大きすぎます。Suisha の一覧ではないようです。',
  'setup.notASetupFile': 'このファイルは Suisha で保存した一覧ではありません。',
  'setup.newerVersion': '新しい版の Suisha で保存された一覧です。Suisha を更新してから開いてください。',
  'setup.otherOs': 'この一覧は {os} で保存されたものです。アプリの入手先が違うため、Suisha で開けるのは同じ種類のシステムで保存した一覧だけです。',
  'setup.fileFilter': 'Suisha の一覧',

  'history.title': '記録',
  'history.empty': 'まだ何も変更していません。',
  'history.scheduled': '自動',
  'history.manual': '手動',
  'history.ok': '完了',
  'history.failed': '失敗',
  'history.cancelled': 'キャンセル',
  'history.skipped': 'スキップ',
  'history.all': 'すべて',
  'history.keep': '記録を残す期間',
  'history.keepNone': '残さない',
  'history.keepDays': '{n} 日',
  'history.keepForever': 'ずっと残す',
  'history.keepCustom': '日数を指定…',
  'history.keepCustomDays': '日数（1〜{max}）',
  'history.keepNote': 'これより古い記録は自動で削除されます。',
  'history.keepNoneNote': '記録は残しません。自動更新が失敗したときは、これまでどおり通知でお知らせします。',
  'history.keepConfirm': '下の記録のうち {n} 件が削除されます。元に戻せません。',
  'history.keepConfirmButton': '削除して変更',
  'history.more': 'さらに表示',
  'history.adminSkipped':
    'apt と snap は飛ばしました。パスワードなしで更新する許可がありません。自動更新をいったんオフにしてからオンにし、パスワードを求められたら入力してください。',
  'action.install': 'インストール',
  'action.remove': '削除',
  'action.update': '更新',
  'action.update-all': 'すべて更新',

  'self.title': 'Suisha 自体',
  'self.available': 'Suisha {v} があります',
  'self.upToDate': 'Suisha {v} は最新です。',
  'self.current': '今の版は {v} です。',
  'self.unknown': '新しい版があるか確認できませんでした。あとでもう一度確認します。',
  'self.viaApt': 'Suisha は、「すべて更新」や自動更新でも、ほかのパッケージと一緒に更新されます。',
  'self.updateNow': '今すぐ Suisha を更新',
  'self.updating': 'Suisha の更新',
  'self.updated': 'Suisha {v} を入れました。再起動すると新しい版になります。',
  'self.restart': 'Suisha を再起動',
  'self.check': '今すぐ確認',
  'self.auto': 'Suisha を自動で更新する',
  'self.autoText':
    '1日に1回、Suisha が自分の新しい版を裏で入れます。オンにするときに1回だけパスワードを聞きます。許可されるのは、Suisha を更新する処理だけです。',
  'self.autoOn': 'これから Suisha は、1日に1回、自動で更新されます。',
  'self.autoCancelled': 'パスワードが入力されなかったため、Suisha の自動更新はオンにしていません。',
  'self.manual':
    'この Suisha は .deb パッケージから入れたものではないので、自分では更新できません。ダウンロードページから .deb パッケージを入れてください。',
  'self.download': 'ダウンロードページを開く',
  'self.notes': '変更点',
  'self.button': 'Suisha {v}',

  'system.restartTitle': '更新を完了するには再起動が必要です',
  'system.restartText': '次の更新を完了するために、Ubuntu が再起動を求めています：{list}',
  'system.restartTextPlain': '更新を完了するために、Ubuntu が再起動を求めています。',
  'system.unneededTitle': '不要になったパッケージが {n} 件あります',
  'system.unneededOne': '不要になったパッケージが 1 件あります',
  'system.unneededText':
    'ほかのパッケージのために入ったもので、今はどこからも使われていません（古いカーネルなど）：{list}',
  'system.cleanUp': '削除する',
  'system.flathubTitle': 'Flatpak にアプリの一覧がまだありません',
  'system.flathubText':
    'Flatpak は入っていますが、ほとんどの Flatpak アプリの配布元である Flathub が未設定です。追加にパスワードは要りません。',
  'system.addFlathub': 'Flathub を追加',
  'system.more': 'ほか {n} 件',
  'system.osTitle': 'macOS のアップデートが {n} 件あります',
  'system.osOne': 'macOS のアップデートが 1 件あります',
  'system.osText': '{list}。インストールは macOS が行います。「ソフトウェアアップデート」を開いて入れてください。',
  'system.osRestart': 'インストールすると Mac が再起動します。',
  'system.openSoftwareUpdate': 'ソフトウェアアップデートを開く',
  'system.osAutoTitle': 'macOS が、自分のアップデートを自動でインストールしない設定になっています',
  'system.osAutoText':
    'macOS 本体のアップデートは、Suisha からは入れられません。macOS に自動で入れさせるには、「ソフトウェアアップデート」を開き、「自動アップデート」で「macOSのアップデートをインストール」をオンにしてください。',
  'system.storeAutoTitle': 'App Store が、アプリを自動でアップデートしない設定になっています',
  'system.storeAutoText':
    'App Store のアプリは、更新の有無を Suisha に表示し、インストールは App Store に任せています。自動で入れさせるには、App Store を開き、メニューバーの「App Store」→「設定…」で「自動アップデート」をオンにしてください。',
  'system.openAppStore': 'App Store を開く',
  'system.masTitle': 'App Store のアプリ {n} 個が、一覧に出ていません',
  'system.masOne': 'App Store のアプリ 1 個が、一覧に出ていません',
  'system.masText':
    '{list}。Suisha は mas という小さなツールで App Store を読みますが、まだ入っていません。入れると、これらのアプリと更新の有無がここに表示されます。',
  'system.installMas': 'mas を入れる',
  'action.clean-up': '不要なパッケージを削除',
  'action.add-flathub': 'Flathub を追加',

  'sources.title': '更新が止まっているアプリがあるかもしれません',
  'sources.text':
    'オフになっている apt の入手元が {n} 件あります。Ubuntu をアップグレードすると、Ubuntu 以外の入手元はオフになります。そこから入れたアプリは今の版のまま止まり、apt は何も知らせません。',
  'sources.textOne':
    'オフになっている apt の入手元が 1 件あります。Ubuntu をアップグレードすると、Ubuntu 以外の入手元はオフになります。そこから入れたアプリは今の版のまま止まり、apt は何も知らせません。',
  'sources.check': '更新があるか調べる',
  'sources.enable': 'オンに戻す',
  'sources.enableAll': '{n} 件をオンに戻す',
  'sources.hide': '今後表示しない',
  'sources.state.updates': 'このコンピューターのアプリの更新があります',
  'sources.state.current': 'ここから入れたアプリがあります。新しい版はまだありません',
  'sources.state.unused': 'ここから入れたものはありません',
  'sources.state.not-ready': 'このバージョンの Ubuntu 向けは、まだありません',
  'sources.state.failed': '読み取れませんでした',
  'sources.without':
    '次のものはどの入手元にもないため、apt では更新されません。ファイルから直接入れたものか、以前の Ubuntu から残っているものです：{list}',
  'action.enable-sources': '入手元をオンに戻す',

  'firmware.title': 'ファームウェアの更新が {n} 件あります',
  'firmware.one': 'ファームウェアの更新が 1 件あります',
  'firmware.text': '「すべて更新」と自動更新には含まれません。再起動してもよいときに、1つずつ入れてください。',
  'firmware.needsRestart': '再起動が必要',
  'firmware.update': '更新…',
  'firmware.confirm':
    '{name} を更新しますか？終わるまで、電源につないだまま、電源を切らないでください。ディスクを暗号化している場合は、回復キーを手元に用意してください。システムのファームウェアを更新すると、入力を求められることがあります。',
  'firmware.confirmButton': '今すぐ更新',
  'firmware.restartText': '次のデバイスの新しいファームウェアは、再起動すると使われます：{list}',
  'action.update-firmware': 'ファームウェアを更新',

  'op.running': '処理しています…',
  'op.done': '完了しました。',
  'op.failed': '一部がうまくいきませんでした。下の詳細を確認してください。',
  'op.cancelled': 'パスワードが入力されなかったため、キャンセルしました。',
  'op.showLog': '詳細を表示',
  'op.hideLog': '詳細を隠す',
  'op.password': 'パスワードを求められたら、入力すると続きが始まります。',

  'hint.app-management':
    'macOS が、Suisha にこのアプリの変更を許可していません。「システム設定 → プライバシーとセキュリティ → アプリ管理」で Suisha をオンにしてから、もう一度更新してください。先に Suisha の再起動を求められることがあります。',
  'hint.needs-password':
    'この更新には管理者のパスワードが必要なため、自動では実行できません。「ホーム」の画面から更新すると、パスワードの入力画面が出ます。',
  'hint.offline':
    'インターネットにつながっていませんでした。何も変更していません。次の自動更新でもう一度試します。',
  'hint.openSettings': 'システム設定を開く',
  'history.caskNeedsPassword':
    'これらのアプリは、更新に管理者のパスワードが必要なため、自動更新では扱いません。「ホーム」の画面から更新してください。',

  'report.lead': 'この問題を開発者に知らせる：',
  'report.github': 'GitHub で報告',
  'report.githubTitle': '内容が入った Issue の画面を開きます。GitHub のアカウントが必要です。',
  'report.direct': 'アカウントなしで報告',
  'report.directTitle': 'この内容を開発者に直接送ります。アカウントは要りません。',
  'report.dialogTitle': 'この報告を開発者に送る',
  'report.dialogText':
    '送るのは、ここに見えている内容だけです。ホームフォルダーとユーザー名は置き換えてあります。送りたくない行は消してください。「送信」を押すまで、何も送りません。',
  'report.details': '詳細',
  'report.note': '補足（任意）',
  'report.notePlaceholder': '何をしていたか、どうなると思っていたか、など',
  'report.contact': '返事がほしいときは、メールアドレス（任意）',
  'report.contactNote': '書かない場合、開発者から返事はできません。',
  'report.send': '送信',
  'report.sending': '送信しています…',
  'report.sent': '送信しました。ありがとうございます。受付番号：{id}',
  'report.sentNoId': '送信しました。ありがとうございます。',
  'report.offline': '報告を送れませんでした。インターネットの接続を確かめて、もう一度試してください。',
  'report.tooMany': '短い時間に報告が集中しています。数分おいて、もう一度試してください。',
  'report.failed': '報告を送れませんでした（{message}）。時間をおいて試すか、GitHub で報告してください。',
  'report.empty': '送る内容がありません。',

  'common.noManagersMac':
    '対応しているパッケージマネージャーが見つかりません。Suisha が扱えるのは Homebrew（brew.sh から入れられます）と、mas というツールを通した Mac App Store です。',
  'auto.explainMac':
    'その時刻になると、macOS が Suisha を起動します。画面を閉じていても動きます。Mac がスリープ中だったときは、復帰したあとで動きます。',
  'auto.masNote':
    'Mac App Store のアプリは含めません。App Store の設定で「自動アップデート」をオンにすると、App Store が自分で更新します。',
  'installed.noteMac':
    '自分で入れたものだけを表示します。依存関係として一緒に入った formula は表示しません。',
  'installed.masRemove': 'App Store のアプリは Finder か Launchpad から削除してください。',
  'installed.masRemoveShort': 'Finder で削除',
  'search.openAppStore': 'App Store で開く',
  'search.masNote': 'App Store のアプリは App Store でインストールします。ボタンを押すと、そのアプリのページが開きます。',
  'updates.openAppStore': 'App Store を開く',
  'updates.masNote':
    'Mac App Store のアプリは App Store で更新します。ボタンを押すと App Store の「アップデート」が開きます。「すべて更新」でも開きます。',
  'self.viaBrew':
    'Suisha は Homebrew の cask なので、「すべて更新」や自動更新でも、ほかのアプリと一緒に更新されます。',
  'self.autoTextMac':
    '1日1回、Homebrew が Suisha の新しい版を裏で入れます。パスワードは要りません。',
  'self.manualMac':
    'このコピーは Homebrew で入れたものではないため、自分では更新できません。新しいディスクイメージをダウンロードするか、Homebrew で入れ直すと、自動で最新に保てます。',
  'self.noBrew': 'Suisha が自分で更新するには、Homebrew で Suisha を入れてください。',
  'os.macos': 'macOS',
  'os.linux': 'Linux',

  'day.0': '日曜日',
  'day.1': '月曜日',
  'day.2': '火曜日',
  'day.3': '水曜日',
  'day.4': '木曜日',
  'day.5': '金曜日',
  'day.6': '土曜日',
};

export type Lang = 'en' | 'ja';
export type LangChoice = Lang | 'auto';

const STORAGE_KEY = 'suisha.language';

function systemLang(): Lang {
  const langs = navigator.languages?.length ? navigator.languages : [navigator.language];
  return langs.some((l) => l?.toLowerCase().startsWith('ja')) ? 'ja' : 'en';
}

function readChoice(): LangChoice {
  try {
    const v = localStorage.getItem(STORAGE_KEY);
    if (v === 'en' || v === 'ja' || v === 'auto') return v;
  } catch {
    // Storage may be unavailable; fall back to automatic.
  }
  return 'auto';
}

export const i18n = $state({ choice: readChoice() as LangChoice, lang: 'en' as Lang });
i18n.lang = i18n.choice === 'auto' ? systemLang() : i18n.choice;

export function setLanguage(choice: LangChoice) {
  i18n.choice = choice;
  i18n.lang = choice === 'auto' ? systemLang() : choice;
  try {
    localStorage.setItem(STORAGE_KEY, choice);
  } catch {
    // Not fatal: the choice just will not be remembered.
  }
  document.documentElement.lang = i18n.lang;
}

export function t(key: Key, params: Record<string, string | number> = {}): string {
  const table: Record<string, string> = i18n.lang === 'ja' ? ja : en;
  let text = table[key] ?? en[key] ?? key;
  for (const [k, v] of Object.entries(params)) {
    text = text.replaceAll(`{${k}}`, String(v));
  }
  return text;
}

/** Translate a message key sent by the Rust side ("key" or "key:detail"). */
export function tMessage(message: string, extra: Record<string, string> = {}): string {
  const [key, ...rest] = message.split(':');
  const detail = rest.join(':');
  if (key in en) {
    return t(key as Key, { message: detail, os: detail ? t(`os.${detail}` as Key) : '', ...extra });
  }
  return message;
}
