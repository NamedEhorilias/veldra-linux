# Veldra Linux — Roblox Compatibility

> **Status**: Documentation only. No packages or workarounds are provided.

## Official Position

**Roblox does not officially support Linux.**

Veldra Linux does not include, distribute, or endorse any unofficial Roblox
client, launcher, APK, or runtime in its base system or official ISO.

## What We Do NOT Do

- ❌ Provide a native Roblox package
- ❌ Include any Roblox binaries in the ISO
- ❌ Download closed-source Roblox files automatically
- ❌ Bypass or disable Roblox anti-cheat systems
- ❌ Spoof OS identity to appear as Windows or Android
- ❌ Store Roblox account tokens or credentials
- ❌ Call unofficial workarounds "official" or "guaranteed"
- ❌ Guarantee that any method will continue to work

## Community Efforts

Third-party community projects may attempt to run Roblox on Linux. If such
projects exist and are legal to distribute, they may appear in the Veldra
community repository with the following requirements:

- Clearly labeled as **unofficial** and **community-maintained**
- Clearly labeled as **not endorsed by Roblox Corporation**
- Include a warning that compatibility may break at any time
- Do not contain embedded Roblox binaries, APKs, or authentication tokens
- Do not circumvent anti-cheat protections
- Do not misrepresent the host operating system

### Example search result

```
$ vld search roblox

roblox-launcher-community    0.0.0    community
  Source:        community
  Support:       unofficial
  Linux support: not provided by Roblox Corporation
  Warning:       Compatibility may change at any time
```

### If no working method exists

```
$ vapp run roblox

Roblox is not officially supported on Linux.
No currently verified Veldra community runtime is available.

For more information:
  https://docs.veldra.org/roblox
```

## User Responsibility

Users who choose to run Roblox through unofficial methods do so at their own
risk. Veldra Linux is not responsible for:

- Account bans resulting from anti-cheat detection
- Data loss or security issues from unofficial clients
- Legal consequences of violating Roblox Terms of Service
- Broken functionality after Roblox updates

## Further Reading

- [Roblox System Requirements](https://en.help.roblox.com/hc/en-us/articles/203312800)
- [Roblox Terms of Use](https://en.help.roblox.com/hc/en-us/articles/115004647846)
