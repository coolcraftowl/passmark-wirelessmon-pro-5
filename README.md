<h1 align="center">Passmark Wirelessmon Pro 5 - Windows Wi-Fi Survey and Signal Monitor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7c3aed?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Passmark Wirelessmon Pro 5, Wi-Fi site survey, channel usage, signal strength monitor, Windows 10/11</i></p>

<p align="center"><img src="./assets/cover.png" alt="Passmark Wirelessmon Pro 5 on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Grab the Installer</h2>

<p align="center">
  <a href="https://coolcraftowl.github.io/passmark-wirelessmon-pro-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A network technician who runs Wi-Fi surveys and troubleshooting calls for small offices, cafes and apartment blocks. Five years with Passmark Wirelessmon Pro 5, mostly on a laptop walking building floors to map coverage and find channel congestion before a client complains.

## Opening question

> Q: What does a typical day with Passmark Wirelessmon Pro 5 look like?

The survey view first, always. I launch a new survey, pick the adapter, and walk the floor while it logs every beacon it hears. The Signal Strength graph gives me the shape of coverage room by room, and the channel usage plot tells me whether the 2.4 GHz band is fighting itself. Everything else comes out of that log afterwards.

## On the workflow
​
> Q: How do you start a new survey project?

I name the survey after the site and date, then confirm the adapter and band before pressing start. Turning off passive-only mode matters: I want active probing so I see every SSID, not just the ones advertising loudly. I also save an initial baseline log from the entrance before I move a single step.

> Q: What happens in the middle of a session when something looks wrong?

I switch from the coverage view to the list of access points sorted by signal strength, then sort again by channel. A sudden drop usually means a co-channel neighbour or an AP stuck at low power. I drop a marker at the spot with the weak reading so the report points at the exact room later.

> Q: How do you finish and hand the survey to a client?

I edit the GPS or manual location tags, then export the summary report with the coverage and channel usage charts. Clients read the signal strength map more than raw numbers, so I include the strongest and weakest readings per area. A short CSV of detected networks goes along for their contractor.

## Hot takes

| Topic | Hot take |
| --- | --- |
| 2.4 GHz band | treat as legacy, plan 5 GHz first |
| Channel width | 20 MHz on 2.4, always |
| Signal floor | minus 70 dBm or nothing |
| Passive scans | slower, but worth it |
| GPS mapping | overrated indoors |

## Closing question
​
> Q: What would you tell someone starting with Passmark Wirelessmon Pro 5 today?
​
Fix your survey naming and save a baseline log before you move. I label every file with site, floor and date from day one, because six months later the folder is useless without it. And calibrate the adapter's reported signal against a known AP once, so your minus 70 dBm rule means something.
​
## Notes

Passmark and Wirelessmon are trademarks of Passmark Software. This page is an independent write-up by a user, not affiliated with or endorsed by the vendor.

<!-- m:0d2c83bb9c -->

