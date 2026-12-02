---
title: Report a problem
summary: Tell Trindle's community about a problem, and see exactly what is in the report before anything is sent.
group: Help
order: 10
---

If there is a problem, write it down in a small window and send it to Buildmorphic, the community that helps build Trindle. Nothing is sent until Send is pressed.

## Switching it on

<!-- ring -->
Reports are off until switched on. Switch on "Ask about problems and sharing reports" in Settings, Crash reports, or answer "Yes, ask me" in the first-run tour. While reports are off, the ring doesn't show the Report a problem button, Trindle asks nothing after a crash, and nothing is sent.
<!-- bar -->
Reports are off until switched on. Switch on "Ask about problems and sharing reports" in Settings, Crash reports, or answer "Yes, ask me" in the first-run tour. While reports are off, the bar doesn't show the Report a problem button, Trindle asks nothing after a crash, and nothing is sent.
<!-- both -->

## How to make a report

<!-- ring -->
1. Open the ring and press the Report a problem button in its lower row.
<!-- bar -->
1. Press the Report a problem button among the tools on the bar.
<!-- both -->
2. In the box "What were you doing?", type what was happening.
3. Press Show details to see the whole report, word for word.
4. Press Send. Or press Cancel to close the window without sending anything.

<!-- ring -->
Pressing the ring button a second time brings the first window to the front instead of opening another.
<!-- bar -->
Pressing the bar button a second time brings the first window to the front instead of opening another.
<!-- both -->

Show details also has Save, which saves the report in the Downloads folder, and Copy, which copies the same text to the clipboard.

## What a report holds

The line in the window states what is sent: the computer model, graphics card and the error, never files, passwords or Wi-Fi names. Show details shows all of it before Send is pressed.

- The words written in the window.
- The last 200 lines of Trindle's own log. A log is a written record of what the computer's programs have done.
- The Trindle version.
- The computer: its model, graphics card, processor and memory.
- After a crash, which program stopped and where it stopped.
- The Buildmorphic username or GitHub name, only if filled in on the Crash reports page.

Nothing else.

![A diagram of two routes. In the Report a problem window, press Send to post the report to Buildmorphic, or press Save or Copy under Show details. After a crash, Trindle asks whether to send a report, with Send or Don't send to press.](img/report-flow.svg "What the picture shows: a diagram of where reports go. It's a drawing, not a screenshot.")

## What is blanked

Before Trindle shows, saves or sends the text, it blanks out anything that names the person.

- The home folder becomes `~`.
- Any other home folder becomes `/home/[name]`.
- The login name, the words of the full name and the computer's name become `[name]`.
- Wi-Fi names, network addresses and hardware addresses are blanked.
- Every email address becomes `[email]`.

The same goes for the words written in the window.

## Where it goes

Send posts the report to Buildmorphic. The window first checks whether reports are being taken, and only then shows Send. While it checks, it shows "Checking." If reports aren't being taken, it shows "Reports are not being taken yet." where Send would be.

If there's no connection, a sent report waits on the computer. It goes on its own when the connection comes back. The window shows "Waiting for a connection."

## What the window shows when there is a problem

Messages appear right where the work is happening.

- "Write a few more words to say what happened." appears if too little is written to send.
- "There is no log to send with it, so it cannot be sent. Save it instead." appears if Trindle can't read its log.
- "Already sent." and "Already saved." appear once the report is sent or saved.
- "Could not save it", with a few words about why, appears if Trindle can't write the file.

## When a program crashes

When one of Trindle's own programs crashes, a notification appears. If reports are switched on, a window asks "A problem occurred. Send a report?" with Send and Don't send. It asks once for each crash.

Crashes of apps stay on the computer. Trindle never sends them.
