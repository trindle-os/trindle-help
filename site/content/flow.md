---
title: Flow
summary: One mouse and keyboard for two Trindle computers. Flow is a plugin.
group: Using Trindle
order: 80
---

With Flow on two Trindle computers, one mouse and keyboard work on both. Moving the pointer off the side of the screen where the other computer sits carries it on there. The keyboard and the clipboard go with it. Moving the pointer back returns to the first computer.

![A diagram of two computers side by side. The pointer leaves the right edge of the first screen and appears on the second.](img/flow-two.svg "What the picture shows: a diagram of how Flow works. It is a drawing, not a screenshot.")

## Setting it up

1. Open Apps and go to the Plugins page. Install Flow on both computers.
2. On the computer whose mouse and keyboard are to be used, switch on **This computer controls the other one** in Flow's settings. It can be either computer.
3. Pair the two computers once. The other computer shows a four-digit number. Type it on the computer that controls.

Nothing is installed until Install is pressed. Flow has a folder of its own, and it can't do anything until it is allowed.

## What Flow asks to allow

Flow asks permission to control the keyboard, mouse and clipboard. Trindle shows a plain warning with the request, because they are powerful things to allow. Even when allowed, Flow can't see the screen or other windows.

Flow also needs the other computer to be able to reach it. Trindle says so plainly and lists the ports. A port is a numbered entry point that a computer uses to talk to another one. The wording is something like "Let other computers on your home network reach it."

If the permission is allowed, Trindle opens exactly those ports, and only for the computers on the home network. Trindle closes them as soon as the permission is taken away or Flow is removed.

To carry a copied file over to the other computer, Flow asks to read the files that are copied. It can then ask Trindle for only the files on the clipboard. It can't see the folders they are in, or the hidden files. It can ask once every two seconds, and only for two minutes after a copy.

## Getting the mouse and keyboard back

![A diagram of what Flow may do once allowed, what it can't do, and two ways to get the mouse and keyboard back.](img/flow-allow.svg "What the picture shows: a diagram of what Flow may and may not do. It is a drawing, not a screenshot.")

- When the screen locks, the mouse and keyboard always come back to the computer they belong to.
- Hold Ctrl, Alt and Shift together for a second, and the mouse and keyboard come back to the computer they belong to, whatever is happening.

While Flow is controlling the mouse and keyboard, Trindle shows its violet in-use dot at the top middle of every screen. Point at the dot to see that it's Flow. See [The in-use dots](in-use-dots.html).

To take the permission away for good, open Settings, then Permissions. In the Plugins card, switch off what was allowed for Flow.

## Related

- [Apps](apps.html): where Flow is installed.
- [The lock screen](lock-screen.html): what locking the screen does to Flow.
- [Glossary](glossary.html): the words plugin and permission.
