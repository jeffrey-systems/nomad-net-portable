<h1 align="center">Nomad Net Portable - Offline Mesh Node Utility for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Nomad Net Portable, portable mesh node, encrypted messaging, Reticulum networking, USB drive app</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Nomad Net Portable on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Windows Install Guide</h2>

<p align="center">
  <a href="https://jeffrey-systems.github.io/nomad-net-portable/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A field network technician who supports community mesh deployments and has run Nomad Net Portable off a USB stick for about two years. Most of the work is site surveys, temporary nodes, and passing encrypted messages between disconnected locations.

## Opening question

> Q: What does a normal day with Nomad Net Portable actually look like?

The stick goes into whatever laptop is on site, and the node comes up with its saved identity and interfaces already configured. From there the day is mostly the NomadNet text browser: checking messages on the local network, moving one small file to the other laptop, and confirming routes before anyone commits to a placement.

## On the workflow
​
> Q: How do you start a new project or site with it?

Fresh stick, fresh identity. I generate a new identity before leaving the office, then configure the Reticulum config only with the interfaces that site will use. For a survey, I usually attach the TCP interface locally first to see the node appear, then disable it and go radio only.

> Q: What happens in the middle of a working session?

The NomadNet browser stays open, and I watch the node list refresh as peers come and go. When someone needs to send a document, I put it in the shared files directory and tell them the URL rather than waiting for a message to cross. The logs get messy on purpose, so I set the log level to info and stop reading unless something actually breaks.

> Q: How do you wrap up and hand off?

I export the identity and config folder together, so the next technician gets exactly the same node on their stick. Then I write the destination hash on a label on the drive, and hand it over. The LXMF message store goes with it, so the history travels too.
​
## Hot takes

| Topic | Hot take |
|---|---|
| Identity | treat it like a credential, never share |
| Log levels | info is the sweet spot |
| File sharing | faster than messaging for anything large |
| Config edits | do them with the node stopped |
| USB drives | cheap ones fail, buy two |

## Closing question
​
> Q: What would you tell someone starting with Nomad Net Portable today?

Generate a named identity first and never demo with the default one. It takes a minute and saves you from having to re-announce a node later. Pick one interface, get it working, and only then add the next one.

## Notes

Nomad Net Portable is a packaging of NomadNet and Reticulum by Mark Qvist and contributors, redistributed here under its open source license. This page is unofficial and not affiliated with the upstream authors.

<!-- m:6a93b9d794 -->
