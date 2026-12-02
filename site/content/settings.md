---
title: Settings
summary: Every setting in one place, page by page, with search and a help button on every page.
group: Using Trindle
order: 40
---

<!-- ring -->
Open Settings from the ring. A side bar down the left lists the pages. A search box above it finds a setting by name.
<!-- bar -->
Open Settings from the bar. A side bar down the left lists the pages. A search box above it finds a setting by name.
<!-- both -->

Each page has a small i beside its name. Press it to open the part of Help about the page.

<!-- ring -->
![The Ring page in Settings. The side bar lists the pages in groups. The page has cards for opening the ring, notifications and the clipboard.](img/settings.png "What the picture shows: Settings, on the Ring page.")
<!-- bar -->
<!-- both -->

Settings save as soon as they change. There are no Save buttons.

## The pages

**Personal**

<!-- ring -->
- **Ring.** Settings for how the ring opens, notifications, the clipboard history, voice, and where things open.
<!-- bar -->
- **Bar.** Settings for how Trindle opens, which screens have a bar, notifications, the clipboard history, voice, and where things open.
<!-- both -->
- **Wallpaper.** Choose the wallpaper here. A still picture can be up to 4K (3840 by 2160) and 20 MB. A moving one can be up to 200 MB. Trindle leaves out a bigger file as soon as it's picked, and a label gives the reason.
- **Appearance.** The theme and highlight colour.
- **Sounds.**

**Devices**

- **Display.** Screen size and other display settings.
- **Audio, Bluetooth and Printers.**
- **Keyboard and mouse.** Layouts, and changes to what any key or button does.
- **Power.** Battery, screen dimming and locking.

**Network**

- **Network, Tailscale and Blocking.**

**System**

- **Users, Snapshots, Region and language, and Date and time.**

**About**

- **About this computer, Thanks and Help.**

Some pages appear only when they are needed, such as the page for plugins and the one for crash reports.

## Appearance and themes

A theme changes how everything in Trindle looks: colours, corners, sizes and spacing. Each theme has a small picture of its look. Press one to change every window at once.

Five come with Trindle: its own deep blue look, Bold, Compact, Midnight and Paper. A theme can include both a dark look and a light one. If it does, Dark and Light appear beside its picture.

![The Appearance page in Settings, showing theme cards for Trindle, Bold and Compact, each with a small picture of the look.](img/settings-appearance.png "What the picture shows: the Appearance page, with a card for each theme. Keep appears at the bottom of the window.")

A new theme is only a trial at first. Without a press on Keep within 30 seconds, the old look comes back by itself. So an unreadable theme never stays.

A theme can't make words too small or too faint to read. The highlight colour stays the one chosen.

## Sound on a TV
Questions: how do I play sound through my TV; why is there no sound from my TV

A TV used as the screen can play the sound too. Open Settings, Audio. On the Speakers and headphones card, switch on Sound through HDMI, the line below Device. The screen's own name shows under it if the TV gives one. Switch it off to go back to the speakers.

- The switch shows when a TV or screen on HDMI or DisplayPort can play sound.
- If the TV's sound card was set to off, Trindle switches the card on first.
- The choice stays after a restart. If the TV is unplugged, sound goes to the speakers until it is plugged in again.

## Users
Questions: how do I add a fingerprint; why is there no Fingerprints card

Settings, Users has a Fingerprints card, shown only when the computer has a fingerprint reader. A saved finger unlocks the screen, as well as the password.

To add one, choose the finger and press Add finger. After the password, touch the reader and lift, as the screen asks, or swipe on a reader that is swiped. To remove one, press its bin button and give the password.

- [Read about the lock screen](lock-screen.html)

## Keyboard and mouse

Any key or mouse button can change here. A key can become another key or button, several keys pressed together, a run of keys, or nothing. It can also do one thing when tapped and another when held.

Ready-made swaps, such as Ctrl and Caps Lock, are a single switch each. A change applies everywhere, starting from the login screen.

![The Keyboard and mouse page in Settings, with cards for the layout, other keys, keys and buttons, programs' keyboards and game controllers.](img/settings-keyboard.png "What the picture shows: the Keyboard and mouse page.")

The following rules prevent a lock-out.

- Ctrl, Alt and an F key always open a text console, whatever is changed. A console is a plain screen of words. Typing `trindle-settings --keys default` there puts every key back.
- Trindle never changes Backspace, Tab, Enter, Esc and Shift on the lock screen and the login screen. Typing the password always works.
- Keyboards and mice that a program creates, such as remapping tools, still type. They can't press protected buttons or type into password prompts. Counts as you can be switched on for one of them, by name.
- Each game controller has its own profile on the Games page.
- Trindle doesn't have layers yet. A layer would let one key switch all the other keys to a second set.

## Power and locking

Power has the battery and the power mode. It also has the settings for keeping the screen awake, when the screen dims, and when the moving clock shows.

Switch the screen lock on in the Locking card, and set how long Trindle waits before it locks.

![The Power page in Settings with a battery picture, the power mode, screen dimming times and a Locking card.](img/settings-power.png "What the picture shows: the Power page. Locking is at the bottom.")

- [Read about the lock screen](lock-screen.html)

## Home folder snapshots
Questions: how do I get back a file I deleted; how do I get an older version of a file; how long are snapshots of my files kept

Open Settings, Snapshots. On the Home folder snapshots card, the switch is called Daily snapshot of home folder. When it is on, Trindle takes one snapshot a day of everyone's whole home folder, including hidden folders such as .config. Changing anything here needs an administrator's password.

- Each snapshot is kept for 3 days, a week, two weeks or a month, then removed. It is a week unless another is chosen.
- A home folder on a disk or subvolume of its own is not included. A subvolume is a separately managed part of a Btrfs disk.
- No snapshot is taken while the disk is nearly full.

To bring back an older version of a file, right-click it in Folders and choose Earlier versions. To bring back something deleted, go to the folder it was in, right-click there and choose Things deleted from here. Then press Put it back beside the one wanted.

## AI programs

Settings has a page called AI programs. It stops programs such as Claude Code and Codex reaching personal files.

In everyday use, the fence keeps AI programs away from personal files, for example if one is tricked into collecting bank statements and sending them out. The protection has limits and is not a guarantee. A determined program, a flaw in the computer's software, or an approved request or a shared folder can still let something through.

![The fence around an AI program: inside it are the program, the system, an empty home and the folders shared with it; documents, ssh keys and passwords are outside.](img/ai-fence.svg "What the picture shows: the fence around an AI program, with personal files outside it.")

Tests of the fence have shown the following, using a made-up home folder.

- A fenced program sees an empty home folder. Documents, ssh keys, the keyring and browser logins aren't there to read.
- It sees only the shared folders, in the same place as they are for the person who shared them.
- Paths that climb up with two dots, and links in a shared folder that point outside it, lead nowhere.
- It can't see other programs, reach the session, or make another box inside its box.
- Any program it installs and runs is fenced too.
- It can't get keys and tokens from the session. It gets only a key typed on the page.
- It can't give itself a folder by writing a settings file.

It can still see the rest of the system, so it can read logs and run commands. Its network access is open unless the limit is switched on on the page.

To share a folder, right-click it in Folders and choose Share with AI programs. Hidden folders and folders that hold keys or mail can never be shared.

Only the programs listed on the page start inside the fence. A program started some other way isn't fenced. The fence can be switched off on the page. Then AI programs can see everything the person can.

## Folders and Settings

Folders has its own settings inside Folders, behind the cog at the end of its top bar. Settings has no page for Folders.

- [Read about Folders](folders.html)

## Help inside Trindle

The Help page works even when the computer is offline. It uses the same plain wording as the site, and it has a search box for words such as Wi-Fi or printer.
