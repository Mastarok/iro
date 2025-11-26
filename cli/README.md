# Iro CLI

The command-line interface for the Iro Archiver. It provides a fast and scriptable way to compress and extract files using the `iro-core` library.

## Installation

You can build the CLI directly from the workspace root:

```bash
cargo build --release -p iro-cli
```

The binary will be available at `../target/release/iro-cli.exe` (Windows) or `../target/release/iro-cli` (Unix).

**Note**: Since `iro-core` is compiled as a dynamic library, you must ensure `iro_core.dll` (Windows), `libiro_core.so` (Linux), or `libiro_core.dylib` (macOS) is in the same directory as the executable or in your system's library path.

## Usage

### Compressing Files (`pack`)

Create a new archive from a list of files or directories.

```bash
# Basic usage
iro pack file1.txt folder/ -o archive.iro

# With password protection
iro pack secret.doc -o secret.iro -p "my-secure-password"

# Set compression level (store, fast, normal, best)
iro pack huge-file.dat -o backup.iro -l best
```

**Options:**
- `-o, --output <PATH>`: Output file path (required).
- `-p, --password <TEXT>`: Password for encryption (optional).
- `-l, --level <LEVEL>`: Compression level: `store`, `fast`, `normal` (default), `best`.

### Extracting Files (`unpack`)

Extract an existing Iro archive.

```bash
# Basic usage
iro unpack archive.iro -o ./output-dir

# With password
iro unpack secret.iro -o ./decrypted -p "my-secure-password"
```

**Options:**
- `-o, --output <PATH>`: Output directory (required).
- `-p, --password <TEXT>`: Password for decryption (optional).

### Verifying Archives (`verify`)

Check the integrity of an archive without extracting it.

```bash
iro verify archive.iro -p "password"
```

### Listing Contents (`list`)

List files inside an archive without extracting.

```bash
iro list archive.iro -p "password"
```

## Development

To run the CLI during development:

```bash
cargo run -p iro-cli -- pack src/ -o test.iro
```
