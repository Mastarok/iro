use crate::crypto::{DecryptReader, EncryptWriter};
use crate::ProgressCallback;
use anyhow::{Context, Result};
use obfstr::obfstr;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use tar::{Archive, Builder};
use walkdir::WalkDir;
use jwalk::WalkDir as JWalkDir;
use zstd::stream::read::Decoder as ZstdDecoder;
use zstd::stream::write::Encoder as ZstdEncoder;

struct ProgressReader<'a, R: Read> {
    inner: R,
    current: u64,
    total: u64,
    callback: Option<&'a dyn ProgressCallback>,
}

impl<'a, R: Read> Read for ProgressReader<'a, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.current += n as u64;
        if let Some(cb) = self.callback {
            cb.on_progress(self.current, self.total, "".to_string());
        }
        Ok(n)
    }
}

pub fn pack(
    sources: &[PathBuf],
    output: &Path,
    password: &str,
    level: i32,
    progress: Option<&dyn ProgressCallback>,
) -> Result<()> {
    // 1. Calculate total size for progress bar
    let mut total_size = 0;
    let mut file_count = 0;

    for source in sources {
        if source.is_dir() {
            for entry in JWalkDir::new(source) {
                let entry = entry.context("Failed to read directory entry")?;
                if entry.file_type().is_file() {
                    total_size += entry.metadata().context("Failed to get metadata")?.len();
                    file_count += 1;
                }
            }
        } else {
            total_size += source.metadata()?.len();
            file_count += 1;
        }
    }

    if let Some(cb) = progress {
        cb.on_progress(0, total_size, format!("Packing {} files", file_count));
    }

    let file = File::create(output).context(obfstr!("Failed to create output file").to_string())?;

    // Chain: File <- EncryptWriter <- ZstdEncoder <- TarBuilder
    let encrypt_writer = EncryptWriter::new(file, password)
        .context(obfstr!("Failed to initialize encryption").to_string())?;

    let mut zstd_encoder = ZstdEncoder::new(encrypt_writer, level)
        .context(obfstr!("Failed to initialize compression").to_string())?;

    // Enable multithreading for zstd (0 = auto-detect cores)
    zstd_encoder.multithread(0)?;
    zstd_encoder.include_checksum(true)?;

    let mut tar_builder = Builder::new(zstd_encoder);

    let mut current_bytes = 0;

    // Add files to tar
    for source in sources {
        if source.is_dir() {
            for entry in WalkDir::new(source) {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    continue;
                }

                let relative_path = path.strip_prefix(source.parent().unwrap_or(source))?;

                let file_size = path.metadata()?.len();
                if let Some(cb) = progress {
                    cb.on_progress(
                        current_bytes,
                        total_size,
                        format!("Adding: {}", relative_path.display()),
                    );
                }
                
                tar_builder.append_path_with_name(path, relative_path)?;
                current_bytes += file_size;
                
                if let Some(cb) = progress {
                    cb.on_progress(current_bytes, total_size, "".to_string());
                }
            }
        } else {
            if let Some(cb) = progress {
                cb.on_progress(
                    current_bytes,
                    total_size,
                    format!("Adding: {}", source.file_name().unwrap().to_string_lossy()),
                );
            }
            tar_builder.append_path_with_name(source, source.file_name().unwrap())?;
            current_bytes += source.metadata()?.len();
            if let Some(cb) = progress {
                cb.on_progress(current_bytes, total_size, "".to_string());
            }
        }
    }

    // Finish tar
    let zstd_encoder = tar_builder.into_inner()?;

    // Finish zstd
    let mut encrypt_writer = zstd_encoder.finish()?;

    // Finish encryption (flush last chunk)
    encrypt_writer.flush()?;

    if let Some(cb) = progress {
        cb.on_progress(total_size, total_size, obfstr!("Packing complete").to_string());
    }

    Ok(())
}

pub fn unpack(
    input: &Path,
    output: &Path,
    password: &str,
    progress: Option<&dyn ProgressCallback>,
) -> Result<()> {
    let file = File::open(input).context(obfstr!("Failed to open input file").to_string())?;
    let file_len = file.metadata()?.len();

    if let Some(cb) = progress {
        cb.on_progress(0, file_len, "Starting unpack...".to_string());
    }

    // Chain: File -> ProgressReader -> BufReader -> DecryptReader -> ZstdDecoder -> TarArchive
    let progress_reader = ProgressReader {
        inner: file,
        current: 0,
        total: file_len,
        callback: progress,
    };
    
    let buf_reader = BufReader::new(progress_reader);

    let decrypt_reader = DecryptReader::new(buf_reader, password)
        .context(obfstr!("Failed to initialize decryption").to_string())?;

    let zstd_decoder = ZstdDecoder::new(decrypt_reader)?;

    let mut archive = tar::Archive::new(zstd_decoder);

    archive
        .unpack(output)
        .context(obfstr!("Failed to unpack archive").to_string())?;

    if let Some(cb) = progress {
        cb.on_progress(file_len, file_len, obfstr!("Unpacking complete").to_string());
    }

    Ok(())
}

pub fn list(input: &Path, password: &str) -> Result<()> {
    let file = File::open(input).context(obfstr!("Failed to open input file").to_string())?;

    // Chain: File -> DecryptReader -> ZstdDecoder -> TarArchive
    let decrypt_reader = DecryptReader::new(file, password)
        .context(obfstr!("Failed to initialize decryption").to_string())?;

    let zstd_decoder = ZstdDecoder::new(decrypt_reader)?;

    let mut archive = tar::Archive::new(zstd_decoder);

    println!("{}", obfstr!("Contents of archive:").to_string());
    println!("{:<10} {:<10} {}", "Type", "Size", "Name");
    println!("{}", "-".repeat(60));

    for file in archive.entries()? {
        let file = file?;
        let path = file.path()?;
        let size = file.size();
        let file_type = if file.header().entry_type().is_dir() {
            "DIR"
        } else {
            "FILE"
        };

        println!("{:<10} {:<10} {}", file_type, size, path.display());
    }

    Ok(())
}

pub fn verify(input: &Path, password: &str) -> Result<()> {
    let file = File::open(input).context(obfstr!("Failed to open input file").to_string())?;
    
    // Chain: File -> DecryptReader -> ZstdDecoder -> TarArchive
    let decrypt_reader = DecryptReader::new(file, password)
        .context(obfstr!("Failed to initialize decryption (wrong password?)").to_string())?;

    let zstd_decoder = ZstdDecoder::new(decrypt_reader)?;

    let mut archive = Archive::new(zstd_decoder);

    for entry in archive.entries()? {
        let mut entry = entry?;
        // Read the entry data to verify checksums (tar checksums and implicit zstd/crypto checks)
        std::io::copy(&mut entry, &mut std::io::sink())?;
    }

    Ok(())
}
