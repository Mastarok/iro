# IRO - Secure Encrypted Archiver

IRO is a high-security, modern encrypted archiving tool written in Rust. It is designed to protect your sensitive data with state-of-the-art cryptography and obfuscation techniques, making it extremely resistant to brute-force attacks and reverse engineering.

## Features

*   **Strong Encryption**: Uses **ChaCha20-Poly1305** (AEAD) for authenticated encryption.
*   **Secure Key Derivation**: Uses **Argon2id** to derive keys from passwords, preventing GPU/ASIC brute-force attacks.
*   **Obfuscation**:
    *   **String Obfuscation**: All sensitive strings in the binary are encrypted at compile time.
    *   **Header Obfuscation**: The file magic header is XOR-masked to hide the file type.
    *   **Random Padding**: Adds random-length padding to the header to obscure the exact file size.
    *   **Dynamic Nonce**: Each data chunk uses a unique, dynamically calculated nonce.
*   **Memory Security**:
    *   **Zeroize**: Passwords and encryption keys are automatically wiped from memory immediately after use or when dropped.
*   **Compression**: Uses **Zstd** for high-performance compression.
*   **Usability**:
    *   Progress bars for packing, unpacking, and verifying.
    *   List contents without unpacking.
    *   Verify archive integrity without unpacking.
    *   Adjustable compression levels.
*   **Stream Processing**: Handles large files efficiently with low memory footprint.

## Installation

Ensure you have Rust installed.

```bash
git clone https://github.com/yourusername/iro.git
cd iro
cargo build --release
```

The binary will be located at `target/release/iro`.

## Usage

### Pack (Encrypt)

Compress and encrypt a file or directory.

```bash
# Interactive password prompt
iro pack ./my_secret_folder ./archive.iro

# Specify password and compression level (1-21, default 3)
iro pack ./data.txt ./data.iro -p "mypassword" -l 10
```

### Unpack (Decrypt)

Decrypt and extract an archive.

```bash
# Interactive password prompt
iro unpack ./archive.iro ./output_folder

# Specify password
iro unpack ./archive.iro ./output_folder -p "mypassword"
```

### List Contents

View the contents of an archive without extracting.

```bash
iro list ./archive.iro
```

### Verify Integrity

Verify the password and integrity of an archive without extracting.

```bash
iro verify ./archive.iro -p "mypassword"
```

## Security Design

1.  **Key Derivation**: User password + Random 32-byte Salt -> Argon2id (tuned for high memory usage) -> 32-byte Key.
2.  **Header Protection**:
    *   Magic bytes are XOR masked.
    *   Random padding (0-255 bytes) is added to obscure file size analysis.
3.  **Encryption**: The data is compressed with Zstd, then split into 1MB chunks. Each chunk is encrypted with ChaCha20-Poly1305 using the derived Key and a unique Nonce (Base Nonce XOR Chunk Index).
4.  **Integrity**: Poly1305 tags ensure that any modification to the ciphertext is detected, and decryption is aborted immediately.
5.  **Memory Safety**: The `zeroize` crate is used to wipe sensitive data (passwords, keys, buffers) from memory as soon as they are no longer needed.

## License

MIT
