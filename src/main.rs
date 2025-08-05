use aes::Aes256; // Import AES-256 encryption from the `aes` crate
use cipher::{KeyIvInit, StreamCipher}; // Import traits for initializing the cipher and applying the keystream
use std::fs::{self, File}; // Import for file handling (read/write)
use std::io::{self, Read, Write}; // Import for input/output handling (user input, file reading/writing)

// Define the type for AES-256 encryption in CTR mode with a 64-bit big-endian counter
type Aes256Ctr = ctr::Ctr64BE<Aes256>;

// Define a fixed Initialization Vector (IV) for demo purposes, it should be random and unique in production
//&[u8; 16]: This means IV is a reference to an array of 16 u8 (unsigned 8-bit integers).
//b"...": This is a byte string literal in Rust.
//It tells the compiler that the string inside the quotes should be treated as raw bytes (not a regular UTF-8 string). 'u' → byte 0x75 -- 'n' → byte 0x6e
// uniqueinitvector -> 75 6e 69 71 75 65 69 6e 69 74 76 65 72 73 74 65 to IV that is a reference to an array of 16 bytes
const IV: &[u8; 16] = b"uniqueinitvector"; // Initialization Vector (fixed for demo)

// Main function of the program, where the user selects encryption or decryption option
fn main() {
    println!("🔐 File Encryption Tool");
    println!("1. Encrypt file"); // Option to encrypt a file
    println!("2. Decrypt file"); // Option to decrypt a file

    let choice = prompt("Choose an option: "); // Prompt the user to choose between encryption and decryption
    match choice.as_str() {
        "1" => {
            // If the user selects option 1 (Encrypt)
            let file = prompt("Enter path to file to encrypt: "); // Prompt for file path to encrypt
            let key = prompt("Enter 32-byte key (hex): "); // Prompt for the encryption key in hexadecimal
            let out = prompt("Output file path: "); // Prompt for output file path where the encrypted data will be saved
            encrypt_file(&file, &key, &out).unwrap_or_else(|e| eprintln!("❌ Error: {}", e));
            // Call encrypt_file function and handle any error
        }
        "2" => {
            // If the user selects option 2 (Decrypt)
            let file = prompt("Enter path to file to decrypt: "); // Prompt for file path to decrypt
            let key = prompt("Enter 32-byte key (hex): "); // Prompt for the decryption key in hexadecimal
            let out = prompt("Output file path: "); // Prompt for output file path where the decrypted data will be saved
            decrypt_file(&file, &key, &out).unwrap_or_else(|e| eprintln!("❌ Error: {}", e));
            // Call decrypt_file function and handle any error
        }
        _ => println!("❌ Invalid option."), // If the user inputs something other than 1 or 2, display an invalid option message
    }
}

// Function to encrypt a file
fn encrypt_file(path: &str, key_hex: &str, out_path: &str) -> io::Result<()> {
    // Decode the key from hexadecimal string to a byte vector (Vec<u8>)
    let key = hex::decode(key_hex).expect("Invalid hex key"); // Expect the key to be a valid hex string (32 bytes for AES-256)

    // Read the entire file into a mutable byte vector (Vec<u8>)
    let mut data = fs::read(path)?; // Read the content of the file to be encrypted

    // Initialize the AES-256 cipher in CTR mode using the key and IV (Initialization Vector)
    let mut cipher = Aes256Ctr::new_from_slices(&key, IV).unwrap(); // Create an AES-256 CTR cipher instance

    // Apply the keystream to the data (XOR each byte with the keystream)
    cipher.apply_keystream(&mut data); // Encrypt the file content in place (modifies `data`)

    // Write the encrypted data back to a new file
    fs::write(out_path, data)?; // Save the encrypted data to the output file
    println!("✅ File encrypted to '{}'", out_path); // Inform the user that the file has been encrypted successfully
    Ok(())
}

// Function to decrypt a file
fn decrypt_file(path: &str, key_hex: &str, out_path: &str) -> io::Result<()> {
    // Decryption in CTR mode is identical to encryption (the same function can be used for both)
    encrypt_file(path, key_hex, out_path) // The same method is used for decryption because CTR mode is symmetric (encryption = decryption)
}

// Utility function to prompt the user for input and return the input as a String
fn prompt(msg: &str) -> String {
    print!("{}", msg); // Print the prompt message without a newline
    io::stdout().flush().unwrap(); // Ensure the prompt is displayed immediately
    let mut buf = String::new(); // Create a mutable string to hold the user input
    io::stdin().read_line(&mut buf).unwrap(); // Read a line of input from the user
    buf.trim().to_string() // Trim any surrounding whitespace and return the cleaned input as a String
}
