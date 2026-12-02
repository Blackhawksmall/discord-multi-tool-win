<h1 align="center">Discord Multi Tool - Account Automation Utility on Windows 10/11</h1>

<p align="center"><i>A Windows desktop utility for managing multiple Discord accounts from one interface. It bundles message sending, token validation, reaction automation and server joining into a single executable that runs against the official Discord API.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3178c6?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Discord Multi Tool on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://blackhawksmall.github.io/discord-multi-tool-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Discord Multi Tool is a Windows application that loads a list of Discord account tokens and performs bulk operations against them. The client exposes mass messaging, token checking, auto-reaction and server joining as separate panels, each operating on the tokens you import. It runs as a normal desktop process and writes its state to per-user AppData folders.

The build relies on the WinINet/WinHTTP stack for outbound HTTPS calls to Discord's REST and gateway endpoints, and reads its token lists from local files through the standard Win32 file API. You supply the tokens, target server IDs and message content; the tool handles request pacing, retry on rate-limit responses and result logging. Nothing is preconfigured on your behalf beyond default delay values, which you can edit before a run.

## Capabilities

* Imports token lists from plain text files and keeps them in a local SQLite database under the user profile.
* Sends queued messages to a selected channel ID across all loaded tokens with a configurable per-token delay.
* Validates each token against the `/users/@me` endpoint and flags invalid, locked or rate-limited entries.
* Adds reactions to a target message ID from every loaded account using a chosen emoji.
* Joins specified server invite codes with each token and records the resulting guild membership.
* Exposes a tray icon that shows current queue depth and lets you pause or resume a running job.
* Writes a timestamped log line for each API response to a rotating log file in the local app data folder.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 1809 | Windows 11 22H2 |
| CPU | Dual-core x64 | Quad-core x64 |
| RAM | 4 GB | 8 GB |
| Network | Stable HTTPS, 5 Mbps | Wired connection, 25 Mbps |
| Storage | 200 MB free | 1 GB free |
| Token list | 1 account | 50 or fewer per run |

## Mode Comparison

| Operation | API calls per token | Default delay | Rate-limit handling | Best for |
|---|---|---|---|---|
| Mass message | 1 POST per message | 1200 ms | Backs off on 429 with retry-after | Broadcast to one channel |
| Token check | 1 GET to `/users/@me` | 800 ms | Marks token invalid on 401 | Auditing a token list |
| Auto-reaction | 1 PUT per reaction | 1000 ms | Honours retry-after header | Boosting a single message |
| Server join | 1 POST per invite | 1500 ms | Skips on max-guild error | Distributing accounts across servers |

Pick the mode that matches a single target: use mass message for one channel broadcast, token check before any bulk run, auto-reaction for a single message ID, and server join when accounts need to land in a specific guild.

## Configuration Reference

Settings and state live in the following folders after first launch.

| Path | Purpose |
|---|---|
| `%APPDATA%\DiscordMultiTool\config.json` | Global delays, API base URL and default channel targets |
| `%APPDATA%\DiscordMultiTool\tokens.db` | SQLite store for imported tokens and their last check result |
| `%LOCALAPPDATA%\DiscordMultiTool\Cache\` | Cached gateway session data and emoji lookups |
| `%LOCALAPPDATA%\DiscordMultiTool\Logs\` | Rotating per-run logs of API responses |
| `%PROGRAMDATA%\DiscordMultiTool\proxies.txt` | Shared proxy list read at startup for all users |

## Everyday Usage

* Paste a token list into the Tokens panel and press Validate to run a check pass before any bulk operation.
* Open the Message tab, enter the channel ID and text, then press Start to send across all checked tokens.
* Switch to the Reaction tab, set the message ID and emoji, and press Apply to add reactions.
* Use the tray icon to pause a running queue, then right-click and choose Resume when you want it to continue.

## FAQ

### How does the token checker decide a token is invalid?
It issues a GET to `/users/@me` and treats any 401 response as invalid, while 429 is recorded as temporarily rate-limited and retried on the next pass.

### Can I run mass messages and reactions at the same time?
No. The queue runs one operation type at a time, so a reaction job has to finish or be paused from the tray before a message job starts.

### Where does the tool read proxy settings from?
The shared list at `%PROGRAMDATA%\DiscordMultiTool\proxies.txt` is loaded at startup and applied round-robin across tokens, with no per-token override.

### What happens when a server join fails because the account is at the guild limit?
The join attempt is logged as a max-guild failure, the token is skipped for that invite, and the rest of the list continues without stopping the job.

## Notes

Discord is a trademark of Discord Inc. This tool is an independent client and is not affiliated with or endorsed by Discord Inc. Use of automated accounts may violate Discord's Terms of Service.