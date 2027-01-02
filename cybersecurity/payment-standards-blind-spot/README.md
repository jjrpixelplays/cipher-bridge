# Valid but Fraudulent: The Blind Spot in Global Payment Standards

> Five checks for an ISO 20022 payment file (pain.001), run before it goes to the bank

▶️ **Watch the video:** [Valid but Fraudulent: The Blind Spot in Global Payment Standards](https://youtu.be/Uffvc5RHB0c) · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Cybersecurity & Networking (bridging to Code & Cloud)  
**Status note:** Facts checked on 1 January 2027.

All names and account numbers are made up. This folder contains no attack code.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`check.py`](./check.py) | Five Checks for a Payment File, and the VS Code demo | run on Linux with Python 3 and lxml on 9 test files, see below |
| [`payment.xml`](./payment.xml) | the VS Code demo | valid against the official pain.001.001.09 schema |
| [`approved.json`](./approved.json) | Check 4 and check 5 | used by `check.py` |

## Run it

1. Download the schema `pain.001.001.09.xsd` from the [ISO 20022 message catalogue](https://www.iso20022.org/iso-20022-message-definitions) (Payments Initiation) and put it in this folder.
2. Run the check:

```bash
pip install -r requirements.txt
python3 check.py payment.xml        # Windows: python check.py payment.xml
```

3. Play the attacker: change the supplier's account in line 19 to `XX69DEMO00009876543210`, save, and run it again. Checks 1 to 3 still pass. Checks 4 and 5 say `STOP`.

| Check | What it answers | Who can answer it |
|---|---|---|
| 1 Format | Is every field in its place? | The standard |
| 2 Account number | Is the IBAN checksum right? | The standard |
| 3 Total | Does the control total match the payments? | The standard |
| 4 Known account | Is this the account that we know for this supplier? | Only you |
| 5 Approved file | Is this exactly the file that a person approved? | Only you |

## What was tested

| Test file | Result |
|---|---|
| Original file | all `PASS` |
| Supplier's account changed | 4 and 5 `STOP` |
| One wrong digit in the account | 2, 4 and 5 `STOP` |
| Amount changed | 3 and 5 `STOP` |
| Amount and total changed | 5 `STOP` |
| A second payment added | 3, 4 and 5 `STOP` |
| A field missing | 1 and 5 `STOP` |
| No account number | 2, 4 and 5 `STOP` |
| A file with a DOCTYPE (XXE attempt) | refused before it is read |

## Before you use it for real

- Keep `approved.json` where nobody in the finance system can change it. If an attacker can edit it, it proves nothing.
- Use a digital signature from the person who approves the file instead of a plain fingerprint.
- A fake "please use our new account" email gets past these checks, because your own team changes the list. Call the supplier back on a number that you already know.
- The fingerprint depends on every character. If Git or an editor changes the line endings of `payment.xml`, check 5 says `STOP`. The `.gitattributes` file prevents that.

## Sources

[ISO 20022 message definitions](https://www.iso20022.org/iso-20022-message-definitions); [BIAN](https://bian.org); [SWIFT: how attacks on payment systems run](https://www.swift.com/modus-operandi-cyber-attack); [MITRE ATT&CK](https://attack.mitre.org); [OWASP: XXE prevention](https://cheatsheetseries.owasp.org/cheatsheets/XML_External_Entity_Prevention_Cheat_Sheet.html)

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
