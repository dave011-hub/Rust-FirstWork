use std::fs;

use rand::rngs::OsRng;
use rand::RngCore;


use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce, aead::{Aead, KeyInit},
};

fn main() {
    println!("*****************Welcome******************");
    println!("This is Encryption_And_Decryption Program .");
    println!("What Would You Like To Do Today ?");
    println!("1 = Encrypt");
    println!("2 = Decrypt");

    let mut choice = String::new();
    std::io::stdin().read_line(&mut choice).unwrap();

    if choice.trim() =="1"{
        encrypt();

    } else if choice.trim() == "2" {
        decrypt();
    }else {
        println!("Invalid Choice");
    }
}

fn encrypt(){
    println!("Please Enter The Name Of The File: ");
    let mut file = String::new();
    std::io::stdin().read_line(&mut file).unwrap();
    let file = file.trim();

    let info = fs::read(file).expect("Could Not Read File");
    println!("Please Make Sure Filename or File Path is correct.");

    let mut bytes_key = [0u8;32];
    let mut nonece_bytes = [0u8;12];
    OsRng.fill_bytes(&mut bytes_key);
    OsRng.fill_bytes(&mut nonece_bytes);

    let key = Key::from_slice(&bytes_key);
    let nonce = Nonce::from_slice(&nonece_bytes);
    let cipher = ChaCha20Poly1305::new(key);

    let encrypted = cipher.encrypt(nonce, info.as_ref()).expect("Encryption Failed");

    fs::write(format!("{}.enc", file),encrypted).unwrap();
    fs::write(format!("{}.key", file),&bytes_key).unwrap();
    fs::write(format!("{}.nonce", file),&nonece_bytes).unwrap();

    println!("Encrypted file saved as {}.enc",file);
    println!("Key saved as {}.key",file);
    println!("Nonce saved as {}.nonce",file);

}

fn decrypt(){
    println!("Enter Your Encrypted File name (.enc): ");
    let mut encname =String::new() ;
    std::io::stdin().read_line(&mut encname).unwrap();
    let encname = encname.trim();

    let base = encname.strip_suffix(".enc").unwrap_or(encname);

    let encrypted = fs::read(encname).expect("Could Not Read Encrypted File");
    let bytes_key = fs::read(format!("{}.key",base)).expect("Could Not Read Key");
    let nonce_bytes = fs::read(format!("{}.nonce",base)).expect("Could Not Read nonce");

    let key = Key::from_slice(&bytes_key);
    
    let nonce = Nonce::from_slice(&nonce_bytes);

    let cipher = ChaCha20Poly1305::new(key);

    let decrypted = cipher.decrypt(nonce, encrypted.as_ref()).expect("Decryption failed");

    fs::write(format!("{}_decrypted.txt",base), &decrypted).unwrap();

    println!("Decrypted file saved as {}_decrypted.txt",base);


}



