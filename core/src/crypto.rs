use anyhow::Result;
use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2,
};
use chacha20poly1305::{
    aead::{AeadInPlace, KeyInit},
    ChaCha20Poly1305, Key, Nonce,
};
use obfstr::obfstr;
use rand::{rngs::OsRng, Rng};
use sha2::{Digest, Sha256};
use std::cmp::min;
use std::io::{self, Read, Write};
use zeroize::{Zeroize, ZeroizeOnDrop};

// 混淆常量
const CHUNK_SIZE: usize = 1024 * 1024; // 1MB
const SALT_LEN: usize = 32;
const NONCE_LEN: usize = 12;
const MAGIC_LEN: usize = 8;

// 使用 SHA256 哈希的前 8 字节作为 Magic，更加隐蔽且难以伪造
fn get_magic() -> [u8; 8] {
    // 使用 obfstr 隐藏原始字符串，防止在二进制中搜索到
    let mut hasher = Sha256::new();
    hasher.update(obfstr::obfstr!("IRO_ARCHIVE_MAGIC_SEED_v1").as_bytes());
    let result = hasher.finalize();

    let mut magic = [0u8; 8];
    magic.copy_from_slice(&result[0..8]);
    magic
}

fn verify_magic(buf: &[u8]) -> bool {
    if buf.len() != MAGIC_LEN {
        return false;
    }
    let magic = get_magic();
    buf == magic
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct IroCrypto {
    key: Key,
}

impl IroCrypto {
    pub fn new(password: &str, salt: &[u8]) -> Result<Self> {
        // 增加计算复杂度: 64MB 内存, 3 次迭代
        let argon2 = Argon2::new(
            argon2::Algorithm::Argon2id,
            argon2::Version::V0x13,
            argon2::Params::new(64 * 1024, 3, 1, None).unwrap(),
        );

        // 由于 Argon2 crate 的 API 主要是为了哈希密码存储，我们需要直接派生密钥
        // 这里我们手动用 password + salt 生成 32 字节的 Key
        let mut key_bytes = [0u8; 32];

        let salt_str = SaltString::encode_b64(salt).map_err(|e| anyhow::anyhow!(e))?;
        let hash = argon2
            .hash_password(password.as_bytes(), &salt_str)
            .map_err(|e| anyhow::anyhow!(e))?;

        let hash_bytes = hash.hash.unwrap();
        // 截取或填充到 32 字节
        let len = hash_bytes.as_bytes().len().min(32);
        key_bytes[..len].copy_from_slice(&hash_bytes.as_bytes()[..len]);

        // 再次混淆 Key，防止内存 dump 直接找到 Argon2 的输出
        for i in 0..32 {
            key_bytes[i] ^= 0xAA;
        }

        Ok(Self {
            key: *Key::from_slice(&key_bytes),
        })
    }
}

pub struct EncryptWriter<W: Write> {
    writer: W,
    cipher: ChaCha20Poly1305,
    nonce_prefix: [u8; NONCE_LEN],
    buffer: Vec<u8>,
    chunk_index: u64,
    _crypto: IroCrypto, // Keep crypto alive to zeroize key on drop
}

impl<W: Write> Drop for EncryptWriter<W> {
    fn drop(&mut self) {
        self.buffer.zeroize();
        self.nonce_prefix.zeroize();
    }
}

impl<W: Write> EncryptWriter<W> {
    pub fn new(mut writer: W, password: &str) -> Result<Self> {
        // 1. Generate Salt
        let mut salt = [0u8; SALT_LEN];
        OsRng.fill(&mut salt);

        // 2. Write Header: Magic + Salt
        writer.write_all(&get_magic())?;
        writer.write_all(&salt)?;

        // 3. Generate Base Nonce
        let mut nonce_prefix = [0u8; NONCE_LEN];
        OsRng.fill(&mut nonce_prefix);
        writer.write_all(&nonce_prefix)?;

        // 4. Add Random Padding to Header (Obscure file size)
        // Length byte (0-255) + Random bytes
        let padding_len: u8 = OsRng.gen();
        writer.write_all(&[padding_len])?;
        let mut padding = vec![0u8; padding_len as usize];
        OsRng.fill(&mut padding[..]);
        writer.write_all(&padding)?;

        // 5. Derive Key
        let crypto = IroCrypto::new(password, &salt)?;
        let cipher = ChaCha20Poly1305::new(&crypto.key);

        Ok(Self {
            writer,
            cipher,
            nonce_prefix,
            buffer: Vec::with_capacity(CHUNK_SIZE + 16), // Reserve space for tag
            chunk_index: 0,
            _crypto: crypto,
        })
    }

    fn flush_chunk(&mut self) -> Result<()> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        // Construct Nonce
        let mut nonce_bytes = self.nonce_prefix;
        let index_bytes = self.chunk_index.to_le_bytes();
        for i in 0..8 {
            nonce_bytes[i] ^= index_bytes[i];
        }
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Encrypt in place
        self.cipher
            .encrypt_in_place(nonce, &[], &mut self.buffer)
            .map_err(|_| anyhow::anyhow!(obfstr!("Encryption failed").to_string()))?;

        // Write Chunk Length + Ciphertext
        let encrypted_len = self.buffer.len() as u32;
        self.writer.write_all(&encrypted_len.to_le_bytes())?;
        self.writer.write_all(&self.buffer)?;

        self.chunk_index += 1;

        // Zeroize buffer (ciphertext) before clearing
        self.buffer.zeroize();
        self.buffer.clear();
        Ok(())
    }
}

impl<W: Write> Write for EncryptWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut total_written = 0;
        while total_written < buf.len() {
            let remaining_space = CHUNK_SIZE - self.buffer.len();
            let to_write = min(remaining_space, buf.len() - total_written);
            self.buffer
                .extend_from_slice(&buf[total_written..total_written + to_write]);
            total_written += to_write;

            if self.buffer.len() == CHUNK_SIZE {
                self.flush_chunk()
                    .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
            }
        }
        Ok(total_written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flush_chunk()
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        self.writer.flush()
    }
}

pub struct DecryptReader<R: Read> {
    reader: R,
    cipher: ChaCha20Poly1305,
    nonce_prefix: [u8; NONCE_LEN],
    buffer: Vec<u8>, // Decrypted data buffer
    buf_pos: usize,
    chunk_index: u64,
    eof: bool,
    _crypto: IroCrypto, // Keep crypto alive
}

impl<R: Read> Drop for DecryptReader<R> {
    fn drop(&mut self) {
        self.buffer.zeroize();
        self.nonce_prefix.zeroize();
    }
}

impl<R: Read> DecryptReader<R> {
    pub fn new(mut reader: R, password: &str) -> Result<Self> {
        // 1. Read and Verify Magic
        let mut magic = [0u8; MAGIC_LEN];
        reader.read_exact(&mut magic)?;
        if !verify_magic(&magic) {
            return Err(anyhow::anyhow!(
                obfstr!("Invalid file format or corrupted").to_string()
            ));
        }

        // 2. Read Salt
        let mut salt = [0u8; SALT_LEN];
        reader.read_exact(&mut salt)?;

        // 3. Read Nonce Prefix
        let mut nonce_prefix = [0u8; NONCE_LEN];
        reader.read_exact(&mut nonce_prefix)?;

        // 4. Read Padding
        let mut padding_len_buf = [0u8; 1];
        reader.read_exact(&mut padding_len_buf)?;
        let padding_len = padding_len_buf[0] as usize;
        let mut padding = vec![0u8; padding_len];
        reader.read_exact(&mut padding)?;

        // 5. Derive Key
        let crypto = IroCrypto::new(password, &salt)?;
        let cipher = ChaCha20Poly1305::new(&crypto.key);

        Ok(Self {
            reader,
            cipher,
            nonce_prefix,
            buffer: Vec::new(),
            buf_pos: 0,
            chunk_index: 0,
            eof: false,
            _crypto: crypto,
        })
    }

    fn read_next_chunk(&mut self) -> io::Result<bool> {
        if self.eof {
            return Ok(false);
        }

        let mut len_buf = [0u8; 4];
        match self.reader.read_exact(&mut len_buf) {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                self.eof = true;
                return Ok(false);
            }
            Err(e) => return Err(e),
        }
        let chunk_len = u32::from_le_bytes(len_buf) as usize;

        // Resize buffer to hold ciphertext
        if self.buffer.len() < chunk_len {
            self.buffer.resize(chunk_len, 0);
        }
        self.buffer.truncate(chunk_len);
        self.reader.read_exact(&mut self.buffer)?;

        // Construct Nonce
        let mut nonce_bytes = self.nonce_prefix;
        let index_bytes = self.chunk_index.to_le_bytes();
        for i in 0..8 {
            nonce_bytes[i] ^= index_bytes[i];
        }
        let nonce = Nonce::from_slice(&nonce_bytes);

        // Decrypt in place
        self.cipher
            .decrypt_in_place(nonce, &[], &mut self.buffer)
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    obfstr!("Decryption failed").to_string(),
                )
            })?;

        self.buf_pos = 0;
        self.chunk_index += 1;
        Ok(true)
    }
}

impl<R: Read> Read for DecryptReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.buf_pos >= self.buffer.len() {
            if !self.read_next_chunk()? {
                return Ok(0);
            }
        }

        let available = self.buffer.len() - self.buf_pos;
        let to_read = min(available, buf.len());
        buf[..to_read].copy_from_slice(&self.buffer[self.buf_pos..self.buf_pos + to_read]);

        // Zeroize the part we just read to be paranoid.
        self.buffer[self.buf_pos..self.buf_pos + to_read]
            .iter_mut()
            .for_each(|b| *b = 0);

        self.buf_pos += to_read;
        Ok(to_read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_encrypt_decrypt_flow() -> Result<()> {
        let password = "secure_password";
        let data = b"Hello, World! This is a secret message.";
        let mut encrypted_data = Vec::new();

        // Encrypt
        {
            let mut writer = EncryptWriter::new(&mut encrypted_data, password)?;
            writer.write_all(data)?;
            writer.flush()?;
        } // writer dropped here

        // Decrypt
        let mut decrypted_data = Vec::new();
        let mut reader = DecryptReader::new(Cursor::new(&encrypted_data), password)?;
        reader.read_to_end(&mut decrypted_data)?;

        assert_eq!(data.to_vec(), decrypted_data);
        Ok(())
    }

    #[test]
    fn test_wrong_password() -> Result<()> {
        let password = "correct_password";
        let wrong_password = "wrong_password";
        let data = b"Secret";
        let mut encrypted_data = Vec::new();

        // Encrypt
        {
            let mut writer = EncryptWriter::new(&mut encrypted_data, password)?;
            writer.write_all(data)?;
            writer.flush()?;
        }

        // Decrypt with wrong password
        let mut reader = DecryptReader::new(Cursor::new(&encrypted_data), wrong_password)?;
        let mut decrypted_data = Vec::new();
        // Should fail at decryption step due to Poly1305 tag mismatch
        let result = reader.read_to_end(&mut decrypted_data);
        assert!(result.is_err());

        Ok(())
    }

    #[test]
    fn test_corrupted_data() -> Result<()> {
        let password = "password";
        let data = b"Important Data";
        let mut encrypted_data = Vec::new();

        // Encrypt
        {
            let mut writer = EncryptWriter::new(&mut encrypted_data, password)?;
            writer.write_all(data)?;
            writer.flush()?;
        }

        // Corrupt the data (flip a bit in the last byte)
        let len = encrypted_data.len();
        if len > 0 {
            encrypted_data[len - 1] ^= 0xFF;
        }

        let mut reader = DecryptReader::new(Cursor::new(&encrypted_data), password)?;
        let mut decrypted_data = Vec::new();
        let result = reader.read_to_end(&mut decrypted_data);

        assert!(result.is_err());
        Ok(())
    }
}
