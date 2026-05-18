# Vaulst

A local-first, encrypted password manager for the desktop, built with Rust and egui.  
Your vault lives on your machine — encrypted at rest with **AES-256-GCM** and secured by **Argon2id** key derivation.

---

## Features

- **Master password vault** — create, unlock, and manage your vault with a single master password
- **AES-256-GCM encryption** — all entries are authenticated-encrypted before touching disk
- **Argon2id key derivation** — your master password is stretched through Argon2 before use
- **Password generator** — configurable length and character types (uppercase, lowercase, digits, symbols)
- **Strength evaluator** — entropy-based scoring with common-password detection and actionable feedback
- **Security Insights dashboard** — view strength distribution, reused passwords, and average entropy
- **Favorites / starring** — pin important entries to the top
- **Password history** — old passwords are tracked per entry
- **Auto-lock** — vault locks after 3 minutes of inactivity, or immediately on window focus loss
- **Clipboard auto-clear** — copied passwords are cleared after 30 seconds
- **Master password re-verification** — sensitive actions (copy, show, CSV export) require re-entering your password within a 2-minute window
- **CSV import / export** — bulk import and export with PIN-backed verification
- **Auto-backup** — timestamped backup before every vault save
- **Tags / categories** — organize entries with comma-separated tags
- **Sortable columns** — sort by Name, URL, or last updated
- **Keyboard shortcuts** — `Esc` (close dialogs), `Ctrl+N` (new entry), `Ctrl+L` (lock vault)
- **Dark theme** — minimalist black design

---

## Encryption

| Mechanism | Detail |
|-----------|--------|
| Key derivation | Argon2id (crate defaults) |
| Cipher | AES-256-GCM (authenticated encryption) |
| Salt | 16 bytes, OS CSPRNG (`OsRng`) |
| Nonce | 12 bytes, OS CSPRNG (`OsRng`) |
| Key size | 256 bits |
| Key hygiene | `Zeroizing` — auto-zeroed on drop |
| File format | `salt (16) + nonce (12) + ciphertext` |

---

## Build & Run

### Prerequisites

- [Rust](https://rustup.rs/) (edition 2021)

### Build

```bash
cargo build --release
```

### Run

```bash
cargo run --release
```

On first launch you'll be prompted to create a master password.  
On subsequent launches, enter the same password to unlock your vault.

The vault is stored in `vaulst.dat` in the working directory.

---

## Usage

| Action | How |
|--------|-----|
| Add entry | Click `+ Add` or press `Ctrl+N` |
| Copy password | Click `Copy` (requires master password re-entry) |
| Show password | Click `Show` (requires master password re-entry) |
| Edit entry | Click `Edit` |
| Delete entry | Click `Del`, confirm |
| View details | Click entry name |
| Star / favorite | Click the star icon |
| Search | Type in the search bar (matches name, URL, notes, tags) |
| Sort | Click column headers (Name / URL) |
| Lock | Click `Lock` or press `Ctrl+L` |
| Export CSV | Click `Export CSV` (requires master password re-entry) |
| Import CSV | Click `Import CSV`, select file |
| Insights | Switch to the `Insights` tab |
| Generate password | In Add/Edit dialog, click `Generate`, configure with `⚙` |
| Close dialog | Press `Esc` |

---

## Safety Considerations

- **Vault data** (`*.dat`, `*.dat.bak.*`) is gitignored — your secrets stay local
- **Clipboard** is cleared 30 seconds after copying a password
- **Session** auto-locks after 3 minutes of inactivity
- **Master password** must be re-entered for copy, show, and CSV export
- Derived key uses `Zeroizing` for secure memory cleanup

---

## License

MIT
