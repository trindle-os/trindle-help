# Changelog

## Unreleased

Help is a program and a repository of its own, split out of Trindle's single program.
- The Folders archive pictures and lines show the new wording, "The password is incorrect".
- The pages use professional wording: "If there is a problem", "Incorrect password", "Not supported yet", and no "went wrong" or "looks wrong".

- The pages say a saved fingerprint unlocks the screen, and the Settings page has a Users section for the Fingerprints card.
- The Settings page explains home folder snapshots and how to bring a file back in Folders.
- The Settings page says how to play sound through a TV with the Sound through HDMI switch.
- The Apps page says what an installed app can do with a file opened with it while its folders switch is off.
- The window opens on a front page with a card for each page on its shelf; reading shows the page's sections down the side, the article beside them, and Previous and Next buttons; links in the writing say where they lead.
- Every picture of the pages (screenshots and drawings) shows in the article, drawn from the program itself with no network; the real error text of a failure shows at the top of its section, above any picture.
- `trindle-help` is built on the Trindle Toolkit from its GitHub repository at a fixed commit, so a clean clone builds.
- One set of pages, `site/content`, makes both the program and the website (`tools/site/docs.rs`).
- Installed as a Debian package that the main Trindle package depends on; `packaging/build-deb.sh` makes it. It is one of the programs a person cannot uninstall.
- `trindle-help --classify TEXT` prints the section a failure's words lead to, for Trindle's own tests.
- Help speaks Japanese and Korean, and a test holds every language to the messages and placeholders English has (`tests/languages.rs`).
- With the bar chosen (`ring_style=bar`), the pages and the words say the bar, its menu and its tools, and never the ring; with the ring they never describe the bar. The two are named Ring and Bar, and nothing says "bottom bar". The choice is read on starting and again when the settings file changes, keeping the place read.
- The website's features page is read from a file named by `--features` or `TRINDLE_FEATURES`, as Trindle keeps that list.
