---
title: Getting started
summary: Put Trindle on a USB stick, try it, install it, and find the way around on the first day.
group: Start
order: 10
---

Trindle is a whole operating system, not a program added to the one already installed. It either replaces what is on the computer or sits beside it.

> Back up everything that matters before starting. Trindle changes how the computer starts up, how login works and how it manages its disks. Trindle is used at the user's own risk.

## Requirements

- A computer with a 64-bit Intel or AMD processor.
- At least 20 GB of free disk space. That can be the whole disk, or room made beside another system.
- A USB stick of 4 GB or more. Writing Trindle to it wipes everything on it.
- About an hour. It often takes less, but don't start ten minutes before the computer is needed.

## Five steps from download to desktop

Nothing on the computer changes until the last step.

![A list of five steps: download the image, write it to a USB stick, start the computer from the stick, try Trindle, press Install Trindle.](img/install-steps.svg "What the picture shows: the five steps in order. It's a diagram, not a real screen.")

1. Download the image. It is one `.iso` file, about 1 GB. An image is a copy of a whole system in one file.
2. Write it to a USB stick with Impression, balenaEtcher or `dd`. With `dd`, first check which device the stick is. Writing to a different device erases that device.
3. Start the computer from the stick. Plug in the stick, switch on the computer and hold the boot menu key. It's F12 on most Lenovo and Dell computers, F9 on HP, and Esc or F11 on others.
<!-- ring -->
4. Try Trindle. It runs from the stick, and the ring, Apps and Settings all work. It writes nothing to the computer's own disk.
<!-- bar -->
4. Try Trindle. It runs from the stick, and the bar, Apps and Settings all work. It writes nothing to the computer's own disk.
<!-- both -->
<!-- ring -->
5. Open the ring and press Install Trindle. The installer changes nothing until Install is pressed on its last page.
<!-- bar -->
5. Open the menu and press Install Trindle. The installer changes nothing until Install is pressed on its last page.
<!-- both -->

If Secure Boot is on, it may need to be switched off first. Secure Boot is a firmware setting that lets only approved software start. Firmware is the small program that runs when the computer switches on, before the system starts.

To try it in a virtual machine first, give the machine plenty of memory and switch 3D graphics on. With too little, everything runs very slowly, and the test judges the virtual machine instead of Trindle.

## What the installer asks

The installer asks four questions, then gives a summary written out in sentences. A mark moves along a line through the steps, so the current position is always clear. Going back is possible at any step, and nothing is written until Install is pressed.

![The installer's questions in order: language, disk, encryption, personal details, and a last page called Ready.](img/installer-questions.svg "What the picture shows: the installer's pages in order. It's a drawing, not a screenshot.")

- **Language.** Choose it once. Trindle sets the keyboard and the time to match. A box for typing tests the keyboard before it is used for a password.
- **The disk.** Use the whole disk and replace everything on it, or keep what is there and share the disk. A slider sets how much room each side gets. Each disk is labelled with what is on it, so the right one is easy to pick.
- **Encryption.** Encryption scrambles the disk so nobody can read it without the key. Choose to type a password before anything else appears, or let the computer's TPM chip unlock the disk by itself. The installer shows which of the options the computer supports. The disk can also stay unencrypted.
- **You.** Enter a full name, a login name, a name for the computer, and a password twice.

The last page, Ready, shows the whole plan. Nothing has changed yet.

![One disk drawn as a strip with three parts: another system that is kept, Trindle, and free space.](img/disk-parts.svg "What the picture shows: an example of a disk shared by two systems. It's a drawing, not a screenshot.")

### Sharing the disk with another system

If a Windows or Linux partition has spare room, the installer offers to keep it and share the disk. A partition is one named part of a disk. The installer shrinks it and puts Trindle in the space that frees up. Both systems then appear in the boot menu.

Before resizing anything, back up the other system. Shut Windows down fully instead of letting it hibernate. Otherwise the installer can't make its partition smaller.

## The first ten minutes

<!-- ring -->
On the first login on an installed computer, the Welcome opens before the ring. It first asks how much the person knows. Then it shows the pages that fit, with moving pictures and very few words. For someone who has used Linux before, it skips what every Linux desktop does. For someone who has used Trindle before, it closes and doesn't come back.
<!-- bar -->
On the first login on an installed computer, the Welcome opens first. It first asks how much the person knows. Then it shows the pages that fit, with moving pictures and very few words. For someone who has used Linux before, it skips what every Linux desktop does. For someone who has used Trindle before, it closes and doesn't come back.
<!-- both -->

<!-- ring -->
![The first page of the Welcome: a picture of a screen with the ring in the middle, and a card that lists what is in the ring.](img/welcome.png "What the picture shows: the first page of the Welcome. It opens only once. To see it again, open All apps and choose Welcome.")
<!-- bar -->
The Welcome opens only once. To see it again, open the menu and choose Welcome.
<!-- both -->

Trindle comes with almost nothing installed. The Welcome offers a choice of apps, such as a browser, email and an office suite. One click installs them all while the reading carries on. There is no browser until one is chosen.

Then do three things.

<!-- ring -->
1. **Join the Wi-Fi.** Open the ring, click the network icon in the middle, switch Wi-Fi on, find the network and press Connect.
<!-- bar -->
1. **Join the Wi-Fi.** Open Settings from the tools on the bar and choose Network. Switch Wi-Fi on, find the network and press Connect.
<!-- both -->
2. **Set the screen size.** Open Settings, then Display. If a change makes the screen unreadable, do nothing. Trindle puts the old setting back after fifteen seconds.
3. **Switch locking on.** Open Settings, then Power. Locking is off until it's switched on. Once it's on, the password unlocks the screen. So can a four-digit PIN, if one is chosen, or a saved fingerprint on a computer with a reader.

<!-- ring -->
![The Wi-Fi page of the ring: a switch for Wi-Fi at the top and a list of made-up networks below it.](img/ring-wifi.png "What the picture shows: the Wi-Fi page of the ring, with made-up network names.")
<!-- bar -->
<!-- both -->

<!-- ring -->
![The ring open on a dark screen: the time in the middle, small round buttons around it and an app on the outer circle.](img/ring.png "What the picture shows: the open ring. Almost everything starts from here.")
<!-- bar -->
<!-- both -->

Help is built into the computer too. Settings has a Help page that works even when the computer is offline. Every page in Settings has a small i beside its name. It opens the part of Help about that page.

## Where to go next

<!-- ring -->
- [The ring](ring.html): how to open everything.
<!-- bar -->
- [The bar](ring.html): how to open everything.
<!-- both -->
- [Apps](apps.html): how to find and install more programs.
- [Quick answers](quick-answers.html): the questions people ask first.
- [The lock screen](lock-screen.html): how the screen locks and how to get back in.
- [Troubleshooting](troubleshooting.html): for when there is a problem.
