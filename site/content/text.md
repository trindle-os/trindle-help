---
title: Text
summary: Trindle's plain text editor. It is simple on purpose, and it works with Markdown.
group: Using Trindle
order: 60
---

Text opens, edits and saves plain text. Text is the default for plain text, Markdown, logs and source files.

![The Text window with a toolbar of round buttons and the words Save and Save as, one tab called Untitled, an empty page with line number 1, and a status line reading Line 1, column 1, 0 words, 0 letters, UTF-8.](img/text.png "What the picture shows: Text with one empty document. The status line at the bottom counts lines, words and letters.")

## The basics

- **Several files at once.** They open as a slim row of tabs, each with its own small close button. That leaves most of the room for the text.
- **Work is never lost.** Text saves as the work goes. Closing something that isn't saved to a file yet makes Text ask first.
- **Saving never loses the old words.** Text writes the new words to a new file next to the document. Then it swaps that file in for the old one in a single step. So the result is always either the whole old file or the whole new one, even if the power goes off halfway. If a save is cut short, Text puts it right the next time it starts.
- **Other encodings.** An encoding is the way letters are stored in a file. As well as UTF-8, Text reads and writes a file in whatever encoding it came in.
- **Recent files.** Text keeps a list of recent files. A setting decides what happens when Text starts. It either reopens the files from last time or starts with one blank document.

## Editing

Text has line numbers, word wrap on or off, find and replace, a word and letter count, and go to line.

Undo and Redo are round buttons in the top bar, after the saving ones. Each one is greyed out when there is nothing to undo or redo.

To find a word:

1. Press Ctrl+H, or the find and replace button in the top bar.
2. Type the word in the find bar that opens.
3. Text shows where the word appears on the page and counts the matches, for example 1 of 2. Use the arrows to move between them.

![Text with a short shopping list open and the word milk found in two places.](img/text-found.png "What the picture shows: the find bar with the word milk, and the matches shown in the list.")

Spell checking uses the dictionaries already on the computer. If none has been chosen in Settings, Text uses British English when it is installed. If it isn't, Text tries the computer's own language, then American English.

The font and its size can be changed. Text looks like the rest of Trindle, dark or light.

## Markdown

Markdown is a way of writing plain text with simple marks for headings and lists. In Markdown mode, a single pane switches between the raw text and the finished look. The two aren't shown side by side. The finished look can be saved as a PDF or HTML file.

## Closing

- The close button in the title bar, or Ctrl+Q, closes Text. If any documents have unsaved work, Text asks about each one in turn.
- Ctrl+W, or a tab's own close button, closes just that document, never Text itself. Closing the last one means that an empty document takes its place.

## Related

- Folders opens a file in Text whenever the file is plain text.

- [Read about Folders](folders.html)
