# Deserialization Bugs: Why Puppet and Roller Fell

> What insecure deserialization is, how gadget chains turn data into code, and how to stop it in Java

▶️ **Watch the video:** _link coming soon_ · 📺 [Cipher Bridge on YouTube](https://www.youtube.com/@CipherBridge)

**Pillar:** Software & Development  
**Status note:** Status as of 22 November 2026. Code tested on JDK 21 where marked; Jackson and SnakeYAML examples follow their documentation.

## Files

| File | Shown on slide | Tested? |
|---|---|---|
| [`SafeRead.java`](./SafeRead.java) | Allowlist Classes With an ObjectInputFilter | tested on JDK 21 |
| [`safer_parsers.java`](./safer_parsers.java) | Safer JSON, YAML and a JVM-Wide Net | SnakeYAML |
| [`find_deser.sh`](./find_deser.sh) | Find Deserialization Sinks in Your Code | run from your repo root |

## What each file does

### `SafeRead.java` – Allowlist Classes With an ObjectInputFilter

- **Allowlist:** Only Order and String
- **Reject the rest:** !* blocks everything else
- **Limit depth:** maxdepth stops nesting tricks

Run / use: `javac SafeRead.java && java SafeRead`

### `safer_parsers.java` – Safer JSON, YAML and a JVM-Wide Net

- **Jackson:** Allowlist subtypes, or no default typing
- **SnakeYAML:** SafeConstructor for untrusted YAML
- **jdk.serialFilter:** A global safety net

Run / use: `javac safer_parsers.java && java safer_parsers`

### `find_deser.sh` – Find Deserialization Sinks in Your Code

- **Common sinks:** readObject, XMLDecoder, XStream
- **Risky settings:** Default typing, extensions
- **Then ask:** Where does this data come from?

Run / use: `bash find_deser.sh`

## Before you run anything

- Read the code first, and run it on a test machine or a copy of your data.
- Files marked _not run_ were written from official documentation but couldn't be executed in our test environment. Treat them as starting points and test them yourself.
- Security scripts here are **defensive**: they check, hunt and harden your own systems. Only run them on systems you own or are authorised to test.

## Sources

Based on Perforce and Apache advisories, Corgea and Help Net Security analysis, and the JDK's JEP 290 documentation, November 2026.

---
[⬅ Back to all videos](../../README.md) · Part of **Cipher Bridge**: _Bridging the Gap Between Code, Cloud, and Cyber._
