# .NET 8 Is Out of Support: Upgrading to .NET 11

> What end of support means, .NET 10 vs 11, what's new in C# 15, and a step-by-step upgrade

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Software & Development  
**Status note:** Status as of 21 November 2026. Check Microsoft's .NET support policy and breaking-changes list before upgrading.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`union.cs`](./union.cs) | Union Types: One of a Fixed Set | example from Microsoft's .NET 11 announcement |
| [`dotnet_eol_scan.py`](./dotnet_eol_scan.py) | Find Everything Still on Old .NET | run from your repo root |
| [`dotnet_upgrade.txt`](./dotnet_upgrade.txt) | Retarget, Rebuild, Re-Image | Dockerfile |

## What each file does

### `union.cs` – Union Types: One of a Fixed Set

- **One declaration:** public union Name(A, B)
- **Exhaustive switch:** The compiler checks every case
- **No default arm:** Missed cases become warnings

### `dotnet_eol_scan.py` – Find Everything Still on Old .NET

- **Project files:** TargetFramework(s) in .csproj
- **Docker images:** dotnet base images below 10
- **global.json:** SDK pins on 8 or 9

Run / use: `python3 dotnet_eol_scan.py`

### `dotnet_upgrade.txt` – Retarget, Rebuild, Re-Image

- **One line in csproj:** net8.0 becomes net11.0
- **Both image stages:** sdk:11.0 and aspnet:11.0
- **Check packages:** Outdated and vulnerable lists

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Microsoft's .NET 11 announcement and support policy, plus coverage by TecAdmin, TechTimes and System Design Academy, 10–14 November 2026.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
