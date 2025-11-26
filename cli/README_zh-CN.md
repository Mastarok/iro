# Iro CLI

Iro 归档工具的命令行接口。它利用 `iro-core` 库，提供了一种快速且可脚本化的文件压缩与解压方式。

## 安装

你可以直接从工作区根目录构建 CLI：

```bash
cargo build --release -p iro-cli
```

编译后的二进制文件位于 `../target/release/iro-cli.exe` (Windows) 或 `../target/release/iro-cli` (Unix)。

**注意**: 由于 `iro-core` 被编译为动态链接库，请确保 `iro_core.dll` (Windows)、`libiro_core.so` (Linux) 或 `libiro_core.dylib` (macOS) 与可执行文件位于同一目录，或位于系统的库路径中。

## 使用方法

### 压缩文件 (`pack`)

将文件或目录打包为新的归档文件。

```bash
# 基本用法
iro pack file1.txt folder/ -o archive.iro

# 带密码保护
iro pack secret.doc -o secret.iro -p "my-secure-password"

# 设置压缩等级 (store, fast, normal, best)
iro pack huge-file.dat -o backup.iro -l best
```

**选项:**
- `-o, --output <PATH>`: 输出文件路径 (必填)。
- `-p, --password <TEXT>`: 加密密码 (可选)。
- `-l, --level <LEVEL>`: 压缩等级: `store` (仅存储), `fast` (快速), `normal` (默认), `best` (最优)。

### 解压文件 (`unpack`)

解压现有的 Iro 归档文件。

```bash
# 基本用法
iro unpack archive.iro -o ./output-dir

# 带密码
iro unpack secret.iro -o ./decrypted -p "my-secure-password"
```

**选项:**
- `-o, --output <PATH>`: 输出目录 (必填)。
- `-p, --password <TEXT>`: 解密密码 (可选)。

### 校验归档 (`verify`)

在不解压的情况下检查归档文件的完整性。

```bash
iro verify archive.iro -p "password"
```

### 查看内容 (`list`)

在不解压的情况下列出归档内的文件。

```bash
iro list archive.iro -p "password"
```

## 开发

在开发过程中运行 CLI：

```bash
cargo run -p iro-cli -- pack src/ -o test.iro
```
