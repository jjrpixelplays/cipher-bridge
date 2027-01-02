# The Package That Survives Uninstall: AdalFlow on PyPI

> Check a computer for the poisoned AdalFlow releases **without starting Python or pip**

▶️ **Watch the video:** [Don't Run pip to Check: The AdalFlow PyPI Attack Explained](https://youtu.be/WC-nVBdT3Cg) · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** AI & Machine Learning, Cybersecurity & Networking (bridging to Code & Cloud)  
**Status note:** Status as of 2 January 2027. Bad releases: `adalflow` 1.1.5 to 1.1.13. Clean: 1.1.4.

This folder contains no malware. The files in `test-folder` are harmless text files that only have the same names as the real ones.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`check.sh`](./check.sh) | Check Without Starting Python, and the VS Code demo | Linux, with sh and bash: found 1.1.9, 1.1.10 and 1.1.13 and both startup files, and left 1.1.1, 1.1.4 and 1.1.14 alone |
| [`check.ps1`](./check.ps1) | mentioned for Windows | PowerShell 7.5 on Linux with the same test files; _not tested_ on Windows yet |
| [`hello.pth`](./hello.pth), [`hello.py`](./hello.py) | the VS Code demo | harmless, they only print a sentence |
| [`pip.conf`](./pip.conf) | Two Settings for Next Time | pip 26.3.1 on 2 January 2027: with it, pip chose `openai` 3.76.1 and `boto3` 1.45.8 from 23 December, not the newest ones from 30 December |
| [`requirements.txt`](./requirements.txt) | Two Settings for Next Time | pip accepted the clean 1.1.4 file and refused it with a changed hash |

## Check a computer

**Don't start Python or pip first**, not even `pip show`. The malware leaves a startup file that runs with every Python start.

```bash
sh check.sh                 # Linux and macOS, the whole computer
sh check.sh ~/projects      # only one folder
```

```powershell
powershell -ExecutionPolicy Bypass -File check.ps1     # Windows, drive C
```

Run it for every user, and with `sudo` on a server. `Nothing found` is a good sign, but not a proof: also search build logs, container images and caches from 24 December 2026, 21:48 UTC on.

## If it finds something

1. Disconnect the computer from the network. Keep the logs. Don't start Python.
2. Remove the startup parts: `zzzz_adlrt.pth`, `_adlrt.py`, the crontab line, and on Linux the `dbus-session-helper` service, its cron file and the login hook.
3. Change every key from a clean computer, and cancel the old ones.
4. Rebuild the machine, the images and the CI runners.

The full list of files and servers is in the [StepSecurity analysis](https://www.stepsecurity.io/blog/adalflow-pypi-supply-chain-attack).

## See the startup file trick (harmless)

```bash
python3 -m venv lab && cp hello.* lab/lib/python3*/site-packages
lab/bin/pip show adalflow
```

```powershell
python -m venv lab; Copy-Item hello.* lab\Lib\site-packages
lab\Scripts\pip show adalflow
```

pip says that the package is not there, but `hello.py` ran first. Python 3.18 and later will ignore such lines in `.pth` files.

## Next time

- `pip.conf`: only use releases that are at least 7 days old (pip 26.1 or newer). For one urgent fix: `pip install --uploaded-prior-to P0D package-name`
- `requirements.txt`: pin the version and the hash, then install with `pip install --require-hashes -r requirements.txt`

## Sources

[StepSecurity](https://www.stepsecurity.io/blog/adalflow-pypi-supply-chain-attack); [Corgea](https://corgea.com/research/adalflow-pypi-compromise-credential-stealer-december-2026); [Python `site` module](https://docs.python.org/3.15/library/site.html); [pip 26.1](https://discuss.python.org/t/announcement-pip-26-1-release/107108); [PyPI](https://pypi.org/project/adalflow/)

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
