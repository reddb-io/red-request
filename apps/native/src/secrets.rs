use std::{fs, path::Path};

use aes_gcm::{
    Aes256Gcm, Key, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use anyhow::{Context, Result, anyhow, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sealed {
    pub iv: String,
    pub ct: String,
}

pub fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|error| anyhow!(error.to_string()))?;
    Ok(bytes)
}

pub fn local_key(create: bool) -> Result<Zeroizing<[u8; 32]>> {
    let entry = keyring::Entry::new("io.reddb.request", "native-master-key")?;
    if !create {
        return read_local_key(&entry, false);
    }
    let directories = directories::BaseDirs::new().context("Locate the user data directory")?;
    let path = directories
        .home_dir()
        .join(".red")
        .join("request")
        .join("native-keyring.lock");
    with_keyring_lock(&path, || read_local_key(&entry, true))
}

fn with_keyring_lock<T>(path: &Path, operation: impl FnOnce() -> Result<T>) -> Result<T> {
    fs::create_dir_all(
        path.parent()
            .context("Keychain lock directory is missing")?,
    )?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .context("Open Red Request keychain lock")?;
    lock.lock().context("Acquire Red Request keychain lock")?;
    operation()
}

fn read_local_key(entry: &keyring::Entry, create: bool) -> Result<Zeroizing<[u8; 32]>> {
    match entry.get_password() {
        Ok(encoded) => {
            let encoded = Zeroizing::new(encoded);
            let raw = Zeroizing::new(STANDARD.decode(encoded.as_bytes())?);
            let mut key = Zeroizing::new([0; 32]);
            ensure!(raw.len() == key.len(), "Invalid local key length");
            key.copy_from_slice(&raw);
            Ok(key)
        }
        Err(keyring::Error::NoEntry) if create => {
            let key = Zeroizing::new(random()?);
            let encoded = Zeroizing::new(STANDARD.encode(*key));
            entry
                .set_password(&encoded)
                .context("Save Red Request key in OS keychain")?;
            Ok(key)
        }
        Err(error) => Err(error).context("Read Red Request key from OS keychain"),
    }
}

pub fn encrypt(key: &[u8; 32], plaintext: &[u8], context: &[u8]) -> Result<Sealed> {
    let nonce = random::<12>()?;
    let ciphertext = Aes256Gcm::new(&Key::<Aes256Gcm>::from(*key))
        .encrypt(
            &Nonce::from(nonce),
            Payload {
                msg: plaintext,
                aad: context,
            },
        )
        .map_err(|_| anyhow!("Encryption failed"))?;
    Ok(Sealed {
        iv: STANDARD.encode(nonce),
        ct: STANDARD.encode(ciphertext),
    })
}

pub fn decrypt(key: &[u8; 32], sealed: &Sealed, context: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    let nonce: [u8; 12] = STANDARD
        .decode(&sealed.iv)?
        .try_into()
        .map_err(|_| anyhow!("Invalid encryption nonce"))?;
    let ciphertext = STANDARD.decode(&sealed.ct)?;
    let plaintext = Aes256Gcm::new(&Key::<Aes256Gcm>::from(*key))
        .decrypt(
            &Nonce::from(nonce),
            Payload {
                msg: &ciphertext,
                aad: context,
            },
        )
        .map_err(|_| anyhow!("Could not unlock the encrypted data"))?;
    Ok(Zeroizing::new(plaintext))
}

pub fn sync_key(passphrase: &str, salt: &[u8; 16]) -> Result<Zeroizing<[u8; 32]>> {
    let mut key = Zeroizing::new([0; 32]);
    argon2::Argon2::default()
        .hash_password_into(passphrase.as_bytes(), salt, &mut *key)
        .map_err(|error| anyhow!(error.to_string()))?;
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sealed_secret_requires_original_key_and_context() -> Result<()> {
        let key = [2; 32];
        let sealed = encrypt(&key, b"test secret", b"token")?;
        assert_eq!(&*decrypt(&key, &sealed, b"token")?, b"test secret");
        assert!(decrypt(&key, &sealed, b"other").is_err());
        assert!(decrypt(&[3; 32], &sealed, b"token").is_err());
        Ok(())
    }

    #[test]
    fn concurrent_first_use_only_initializes_a_single_key() -> Result<()> {
        use std::sync::{
            Barrier, Mutex,
            atomic::{AtomicUsize, Ordering},
        };

        let directory = tempfile::tempdir()?;
        let lock = directory.path().join("native-keyring.lock");
        let start = Barrier::new(2);
        let mock_keychain = Mutex::new(None);
        let created = AtomicUsize::new(0);
        let results = std::thread::scope(|scope| {
            let writer = || -> Result<[u8; 32]> {
                start.wait();
                with_keyring_lock(&lock, || {
                    if let Some(key) = *mock_keychain.lock().unwrap() {
                        return Ok(key);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(30));
                    let key = random()?;
                    *mock_keychain.lock().unwrap() = Some(key);
                    created.fetch_add(1, Ordering::Relaxed);
                    Ok(key)
                })
            };
            let first = scope.spawn(writer);
            let second = scope.spawn(writer);
            (first.join().unwrap(), second.join().unwrap())
        });
        assert_eq!(results.0?, results.1?);
        assert_eq!(created.load(Ordering::Relaxed), 1);
        Ok(())
    }
}
