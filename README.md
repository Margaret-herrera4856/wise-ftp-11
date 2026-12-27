<h1 align="center">Wise FTP 11 - File Transfer Client for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-06b6d4?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Wise FTP 11 - FTP client, scheduled transfers, remote directory editing, Windows</i></p>

<p align="center"><img src="./assets/cover.png" alt="Wise FTP 11 on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://margaret-herrera4856.github.io/wise-ftp-11/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A web agency sysadmin who has run Wise FTP 11 for about four years, handling client site uploads, nightly content backups and server migrations. Most work is small and repetitive, which is exactly why the scheduler matters.

## Opening question

> Q: What does a normal day with Wise FTP 11 actually look like?

The user opens it first thing and checks the transfer queue from overnight. Nightly uploads to three client servers run on the scheduler, so the morning is mostly reading logs. Then it is manual: drag a build folder to staging, compare file dates in the remote directory panel, overwrite what changed.

## On the workflow

> Q: How do you start a project in Wise FTP 11?

A site profile per client, saved with host, credentials and root path. The user keeps one profile per environment rather than one per client, so staging and production are separate entries. Opening a profile restores both panes where they were left, local folder on one side, remote root on the other.

> Q: What happens in the middle of a working session?

Mostly comparisons and small fixes. The remote directory editor handles renaming and permissions without leaving the client, which saves a round trip to a shell. For bigger drops the user queues transfers instead of dragging, so a dropped connection only resumes the failed item instead of restarting everything.

> Q: How do you finish and hand off a job?

The scheduler takes over. The user sets a timed transfer task for the deploy window, with overwrite rules for changed files only, then closes the laptop. In the morning the log tells the story. For one off deliveries, a saved transfer list means the same set can be replayed for the next client.

## Hot takes

| Topic | Hot take |
|---|---|
| Scheduler | worth learning early |
| Profiles | one per environment, always |
| Bandwidth limits | best kept at defaults |
| Remote editing | underrated, use it more |
| Passive mode | leave it on unless something breaks |

## Closing question
​
> Q: What would you tell someone starting with Wise FTP 11 today?

Set up one profile per environment before the first upload, never one per client. It feels like extra setup on day one, but it means you always know where a transfer is going, and the scheduler inherits the right paths instead of you retyping them.

## Notes
​
Wise FTP 11 is a product of its respective developer. Windows is a trademark of Microsoft. Feature behaviour and interface labels may differ between builds, so check the vendor documentation for your version.

<!-- m:f8aac9c7dc -->
