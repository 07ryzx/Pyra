# Pyra

**Pyra** is an open-source modification for **Discord Phoenix** (Discord's native Rust client) that adds **Rust Plugins**, **Themes**, **CSS Styling**, and a dedicated **Pyra** Settings Category.

## Features

- **Pyra Settings Category** inside Discord Phoenix Settings:
  - **Pyra**: Safe Mode, Auto-Update, Developer Mode, CSS Hot-Reload
  - **Plugins**: Manage Plugins & browse the **Plugin Catalog**
  - **Themes**: Manage Themes, browse the **Theme Catalog**, and edit custom CSS in the **CSS Editor**
- **26 Built-in Rust Plugins** including:
  - `ReadAllMessagesButton`, `SilentTyping`, `Translate`, `CustomRPC`, `MessageLogger`, `ShowHiddenChannels`, `FakeNitro`, `DoNotTrack`, `ClearURLs`, `RevealAllSpoilers`, `AlwaysAnimate`, `QuickDelete`, `CopyUserID`, `DeveloperMode`, `TypingIndicators`, `MemberCount`, `BetterFolders`, `PinDMs`, `RelationshipNotifier`, `ServerInfo`, `ImageZoom`, `TimestampFormat`, `SpotifyControls`, `AutoIdle`, `AccountSwitcher`, `VoiceMessages`
- **CSS Styling & Theme Engine**:
  - Full CSS cascade, specificity, `!important`, `@import`, `var(--token)` resolution, and built-in **Catppuccin Mocha**, **Midnight AMOLED**, and **Tokyo Night** themes
- **PyraManager (`PyraManager-1.0.0.exe`)**:
  - Borderless Discord-styled Windows installer GUI supporting **Install**, **Uninstall**, and **Repair**

## Download

Download `PyraManager-1.0.0.exe` from the [GitHub Releases](https://github.com/07ryzx/Pyra/releases) page.

## Building from Source

```bash
cargo test --workspace
cargo build --release -p pyra-manager
cargo run -p pyra-cli -- demo
```

## License

MIT License — see [LICENSE](LICENSE).
