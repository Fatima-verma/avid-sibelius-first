<h1 align="center">Avid Sibelius First - Sheet Music Notation Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-dc2626?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Avid Sibelius First - music notation software, score playback, MIDI input, sheet music editor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Avid Sibelius First on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Start the Installer</h2>

<p align="center">
  <a href="https://fatima-verma.github.io/avid-sibelius-first/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added automatic beaming and spacing cleanup to the Layout panel so imported MIDI phrases land on the page in readable form.
* Fixed a crash when exporting MusicXML files that contained nested tuplets and repeat barlines.
* Improved playback responsiveness on large scores by preloading instrument sounds before the first playhead move.
* Removed the legacy ScoreMover dialog; note spacing is now handled entirely from the Layout panel.
* Updated the bundled sound library to version 2.4 with revised string and woodwind samples.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Layout panel beaming cleanup, MusicXML crash fix, faster playback start |
| 2026.1 | 2026-01-14 | MIDI capture quantize options, new percussion notation palette |
| 2025.4 | 2025-11-19 | Sound library 2.3, part extraction fixes, PDF export margins |
| 2025.3 | 2025-09-23 | Dynamic parts improvements, keyboard shortcuts editor refresh |
| 2025.2 | 2025-07-08 | ScoreMover retirement, chord symbol entry fixes, startup speed |

## Core features
​
* Convert played MIDI notes into formatted notation with rhythm and pitch cleanup.
* Transcribe single-line and multi-staff input from a MIDI keyboard or controller.
* Play back scores with bundled instrument sounds and adjustable tempo.
* Edit scores with mouse, MIDI keyboard, or step-time and real-time note entry.
* Extract and format individual instrument parts from a full score.
* Export to PDF, MIDI, MusicXML, and audio for sharing or review.
* Work with chord symbols, lyrics, repeats, and tuplets in a single score view.
* Reflow notation automatically when measures, staves, or page size change.
​
## Migration from previous versions

Scores saved in the previous major version open directly in 2026.2, and the score file format is unchanged. The ScoreMover dialog has been removed, so any custom note spacing you set there now needs to be recreated in the Layout panel. Sound library files from the previous version are replaced on first launch, and preference settings carry over with the existing user profile.

Before upgrading, back up your scores folder and export any custom house styles from the Appearance menu. Run the 2026.2 installer, let it finish the sound library update, then open a copy of one representative score to confirm layout and playback before replacing your working files. If you kept a custom Start menu or taskbar shortcut, recreate it after the install completes.
​
## FAQ

### Can I open scores created in Sibelius or other notation apps?
Yes. MusicXML, MIDI, and Sibelius score files open through File > Open, and imported scores keep their notes, lyrics, and chord symbols so you can reformat them in Sibelius First.

### How does real-time MIDI entry handle uneven playing?
Real-time entry quantizes incoming notes to the nearest beat division you choose, and you can set the smallest note value in the Note Input panel. After recording, select the passage and use the Layout panel to clean up beaming and spacing.

### What audio formats can I export for rehearsal tracks?
You can export scores as WAV or MP3 audio using the bundled sounds, with tempo and mix settings taken from the current playback configuration. Export runs from File > Export > Audio.

### Do parts I extract stay linked to the full score?
Extracted parts remain dynamic by default, so edits to notes, lyrics, or dynamics in the full score appear in the corresponding part. You can break the link for a single part from the Parts panel if a player needs a frozen copy.

## Notes

Avid, Sibelius, and Sibelius First are trademarks of Avid Technology, Inc. Windows is a trademark of Microsoft Corporation. This page describes the Windows release of Sibelius First and is not affiliated with or endorsed by Avid Technology.

<!-- m:4329fe7ae5 -->
