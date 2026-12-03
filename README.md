<h1 align="center">Cinematic Studio Woodwinds - Orchestral Woodwind Sample Library on Windows 10/11</h1>

<p align="center"><i>Cinematic Studio Woodwinds is a sampled woodwind instrument library built around solo flute, oboe, clarinet, and bassoon. It is aimed at composers and producers who mock up orchestral scores on a Windows machine and need expressive, playable woodwind lines rather than stiff one-shot samples.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ff8c00?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Cinematic Studio Woodwinds on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ekoyoung.github.io/cinematic-studio-woodwinds/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Cinematic Studio Woodwinds

Cinematic Studio Woodwinds is an orchestral sample library from Cinematic Studio Series that puts four solo woodwind instruments, flute, oboe, clarinet, and bassoon, into a single playable instrument. What sets it apart from generic orchestral sample packs is its focus on recorded legato transitions: the interval movements between notes were captured from real players, so melodic lines connect the way a live woodwind section does instead of relying on synthetic crossfades.

The library was built for film scoring, trailer work, and orchestral mockups where woodwinds carry exposed melodic material. On Windows it runs as a virtual instrument inside a DAW or a sample player host, loads its samples from a dedicated library folder on disk, and sits alongside your strings, brass, and percussion libraries in the same project. A configurable reverb stage lets you place the woodwinds in the same acoustic space as the rest of the orchestra without leaving the instrument.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core 2.5 GHz | Eight-core 3.5 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU or network | No dedicated GPU needed; internet for download and activation | Any modern display adapter |
| Storage | 40 GB free on an internal drive | 80 GB free on an SSD |
| Host | 64-bit VST3 or standalone sample player | 64-bit DAW with VST3 support and low-latency audio interface |

## What It Does

* Loads solo flute, oboe, clarinet, and bassoon as separate playable instruments inside your DAW.
* Plays recorded legato transitions between notes so melodic lines move with natural phrasing.
* Switches between articulations such as sustained, staccato, and trills through keyswitches while you play.
* Applies a configurable reverb stage that places the woodwinds in a shared orchestral space.
* Streams samples from disk so large multisampled instruments load without filling your RAM.
* Saves articulation and reverb settings with your project so each session recalls the same sound.
* Balances microphone positions so you can dial the woodwinds forward or blend them into the section.

## Why It's Useful

Woodwind parts are often the hardest thing to fake with samples. A flute melody that sounds convincing on a single held note falls apart the moment it moves, because the listener hears the seam between samples. Recorded legato transitions remove that seam, which means a composer sketching a cue at midnight can write a flowing oboe line and actually hear the phrasing they intended instead of a sequence of disconnected tones.

Mockups also live or die on whether the sections sound like they share a room. If the strings were recorded in a hall and the woodwinds arrive bone dry, the mix never comes together no matter how much reverb you add afterward. Having the reverb stage built into the instrument, and saved per project, means the woodwinds start in the right space and stay there as you revise.

Finally, solo woodwind writing is exposed writing. There is nowhere to hide a bad sample behind a wall of strings, so players reach for a library where the individual instruments hold up on their own. Having all four core woodwinds in one consistent library keeps the tone and the workflow uniform across a whole section.

## Getting Started

1. Download the library installer from your account page and run it, pointing the library folder at an internal SSD with at least 40 GB free.
2. Activate the library with your license key when the installer prompts you.
3. Open your DAW, scan for new VST3 plugins, and add Cinematic Studio Woodwinds to an instrument track.
4. Load the flute patch first, then set your audio interface buffer to 128 or 256 samples for comfortable playing latency.
5. Play a short legato phrase across a few notes and confirm the transitions sound connected rather than stepped.
6. Open the reverb panel, choose a hall preset, and save the project so the setting is recalled next session.

## Common Tasks

**Write a legato melody for oboe.** Load the oboe patch, hold a note and play the next one without releasing the first, and the recorded transition triggers automatically. Adjust the legato speed control if the slide feels too slow for the tempo.

**Switch articulation mid-phrase.** Assign the staccato and trill articulations to keyswitches below your playing range, then press the keyswitch before the note you want changed. The instrument switches instantly without reloading the patch.

**Place the woodwinds in the same hall as the strings.** Open the reverb panel, pick a hall preset that matches your string library, and raise the wet level until the woodwinds sit behind the close mics. Save the preset so the other three instruments recall the same setting.

**Reduce RAM load on a large project.** Open the sample player settings, lower the preload buffer size, and confirm samples stream from the SSD. Restart the project and check that the woodwind tracks load without dropouts during playback.

## FAQ

### Can I use Cinematic Studio Woodwinds without a full DAW?

You need a host that supports 64-bit VST3 instruments. Most composers run it inside a DAW, but a standalone sample player that loads VST3 plugins will also work for auditioning patches.

### Does the library include ensemble woodwinds or only solos?

The core instruments are solo flute, oboe, clarinet, and bassoon. You build section parts by layering or doubling the solo instruments rather than loading a pre-made ensemble patch.

### How much disk space does the full library take after installation?

Plan for roughly 40 GB for the samples and instrument data, and leave extra headroom on the drive for updates. An SSD is strongly recommended because the instruments stream from disk during playback.

### Can I move the library to a different drive later?

Yes. Use the sample player's library relocation option to point at the new folder path, then rescan so the instrument finds its samples. Avoid moving files manually while a project that uses them is open.

## Notes

Cinematic Studio Woodwinds is a product of Cinematic Studio Series. Windows, VST, and DAW names mentioned here are trademarks of their respective owners. This page describes the library for reference and does not grant any license to the software or its samples.