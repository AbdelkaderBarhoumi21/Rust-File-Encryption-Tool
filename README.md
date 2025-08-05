# 🔐 File Encryption Tool

This is a simple file encryption and decryption tool written in Rust using **AES-256** encryption in **CTR** (Counter) mode. It uses a fixed Initialization Vector (IV) for demonstration purposes. The tool allows you to encrypt and decrypt files with a 32-byte key (provided in hexadecimal format).

## Features
- Encrypt files using AES-256 in CTR mode.
- Decrypt files using the same key and IV (AES-256 CTR is symmetric).
- User-friendly command-line interface to prompt for necessary inputs (file paths, encryption key, etc.).

## Prerequisites
- **Rust**: Ensure you have Rust installed on your machine. If not, you can follow the instructions on the [official Rust website](https://www.rust-lang.org/tools/install).

- **Dependencies**: This project uses the following dependencies:
  - `aes = "0.8"`: AES encryption implementation for 256-bit keys.
  - `cipher = "0.4"`: Provides traits for stream ciphers.
  - `hex = "0.4"`: A library to decode hexadecimal strings.
