# IRO - 安全加密归档工具

IRO 是一个用 Rust 编写的高安全性现代加密归档工具。它旨在通过最先进的密码学和混淆技术保护您的敏感数据，使其极难被暴力破解或逆向工程分析。

## 功能特性

*   **强加密**: 使用 **ChaCha20-Poly1305** (AEAD) 进行认证加密。
*   **安全密钥派生**: 使用 **Argon2id** 从密码派生密钥，有效防止 GPU/ASIC 暴力破解。
*   **混淆技术**:
    *   **字符串混淆**: 二进制文件中的所有敏感字符串都在编译时进行了加密。
    *   **Header 混淆**: 文件头 Magic 经过 XOR 掩码处理，隐藏文件类型。
    *   **随机填充**: 在文件头添加随机长度的填充数据，模糊文件大小分析。
    *   **动态 Nonce**: 每个数据块使用唯一的、动态计算的 Nonce。
*   **内存安全**:
    *   **Zeroize**: 密码和加密密钥在使用后或被丢弃时会自动从内存中擦除。
*   **高效压缩**: 使用 **Zstd** 进行高性能压缩。
*   **易用性**:
    *   打包、解包和验证时显示进度条。
    *   支持不解压查看归档内容列表。
    *   支持不解压验证归档完整性。
    *   可调节的压缩级别。
*   **流式处理**: 高效处理大文件，内存占用低。

## 安装

确保您已安装 Rust 环境。

```bash
git clone https://github.com/yourusername/iro.git
cd iro
cargo build --release
```

编译后的二进制文件位于 `target/release/iro`。

## 使用方法

### 打包 (Pack)

压缩并加密文件或目录。

```bash
# 交互式输入密码
iro pack ./my_secret_folder ./archive.iro

# 指定密码和压缩级别 (1-21, 默认为 3)
iro pack ./data.txt ./data.iro -p "mypassword" -l 10
```

### 解包 (Unpack)

解密并提取归档文件。

```bash
# 交互式输入密码
iro unpack ./archive.iro ./output_folder

# 指定密码
iro unpack ./archive.iro ./output_folder -p "mypassword"
```

### 查看列表 (List)

不解压直接查看归档内容。

```bash
iro list ./archive.iro
```

### 验证 (Verify)

不解压直接验证密码正确性和归档完整性。

```bash
iro verify ./archive.iro -p "mypassword"
```

## 安全设计

1.  **密钥派生**: 用户密码 + 随机 32 字节 Salt -> Argon2id (高内存消耗配置) -> 32 字节 Key。
2.  **Header 保护**:
    *   Magic 字节经过 XOR 掩码处理。
    *   添加随机填充 (0-255 字节) 以模糊文件大小。
3.  **加密流程**: 数据先经 Zstd 压缩，然后分割成 1MB 的块。每个块使用派生的 Key 和唯一的 Nonce (Base Nonce XOR Chunk Index) 通过 ChaCha20-Poly1305 进行加密。
4.  **完整性校验**: Poly1305 标签确保密文的任何修改都会被检测到，并立即中止解密。
5.  **内存安全**: 使用 `zeroize` crate 确保敏感数据（密码、密钥、缓冲区）在不再需要时立即从内存中擦除。

## 许可证

MIT
