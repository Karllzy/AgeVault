//! Thin layer over the `age` crate: recipients, identities and key generation.

use std::io::BufReader;

use age::secrecy::{ExposeSecret, SecretString};
use age::{Encryptor, Identity, IdentityFile, Recipient};
use anyhow::{Result, anyhow, bail};

/// How a file is going to be encrypted.
pub enum EncryptKey {
    Passphrase(SecretString),
    Recipients(Vec<Box<dyn Recipient + Send>>),
}

impl EncryptKey {
    pub fn encryptor(&self) -> Result<Encryptor> {
        Ok(match self {
            EncryptKey::Passphrase(p) => {
                Encryptor::with_user_passphrase(SecretString::from(p.expose_secret().to_owned()))
            }
            EncryptKey::Recipients(rs) => {
                Encryptor::with_recipients(rs.iter().map(|r| r.as_ref() as &dyn Recipient))
                    .map_err(|e| anyhow!("{e}"))?
            }
        })
    }
}

/// How a file is going to be decrypted.
pub enum DecryptKey {
    Passphrase(SecretString),
    Identities(Vec<Box<dyn Identity + Send + Sync>>),
}

/// Parses recipients, one per line. Blank lines and `#` comments are ignored.
/// Accepts post-quantum `age1pq1…`, classic `age1…` and `ssh-ed25519` / `ssh-rsa` keys.
pub fn parse_recipients(text: &str) -> Result<Vec<Box<dyn Recipient + Send>>> {
    let mut out: Vec<Box<dyn Recipient + Send>> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        out.push(parse_recipient(line).map_err(|e| anyhow!("line {}: {e}", i + 1))?);
    }
    if out.is_empty() {
        bail!("no recipients");
    }
    Ok(out)
}

// Classic X25519 and SSH recipients are deprecated in age 0.13 because they are not
// post-quantum, but they are still widely used, so we keep supporting them.
#[allow(deprecated)]
fn parse_recipient(s: &str) -> Result<Box<dyn Recipient + Send>> {
    if s.starts_with("age1pq1") {
        return s
            .parse::<age::pq::Recipient>()
            .map(|r| Box::new(r) as _)
            .map_err(|e| anyhow!("{e}"));
    }
    if s.starts_with("age1") {
        return s
            .parse::<age::x25519::Recipient>()
            .map(|r| Box::new(r) as _)
            .map_err(|e| anyhow!("{e}"));
    }
    if s.starts_with("ssh-") {
        return s
            .parse::<age::ssh::Recipient>()
            .map(|r| Box::new(r) as _)
            .map_err(|e| anyhow!("{e:?}"));
    }
    bail!("unrecognised recipient: {}", shorten(s))
}

/// Reads an age identity file (`AGE-SECRET-KEY-…`), as written by `age-keygen` or this app.
pub fn load_identities_from_text(text: &str) -> Result<Vec<Box<dyn Identity + Send + Sync>>> {
    let file = IdentityFile::from_buffer(BufReader::new(text.as_bytes()))?;
    let ids = file.into_identities().map_err(|e| anyhow!("{e}"))?;
    if ids.is_empty() {
        bail!("no identities found");
    }
    Ok(ids)
}

/// A freshly generated key pair, in the textual formats age uses.
pub struct KeyPair {
    pub public: String,
    pub secret: SecretString,
}

impl KeyPair {
    pub fn generate(post_quantum: bool) -> Self {
        if post_quantum {
            let id = age::pq::Identity::generate();
            KeyPair {
                public: id.to_public().to_string(),
                secret: id.to_string(),
            }
        } else {
            #[allow(deprecated)]
            let id = age::x25519::Identity::generate();
            KeyPair {
                public: id.to_public().to_string(),
                secret: id.to_string(),
            }
        }
    }

    /// Contents of an identity file in the same layout `age-keygen` produces.
    pub fn identity_file_contents(&self, created: &str) -> String {
        format!(
            "# created: {created}\n# public key: {}\n{}\n",
            self.public,
            self.secret.expose_secret()
        )
    }
}

pub fn shorten(s: &str) -> String {
    if s.chars().count() > 24 {
        format!("{}…", s.chars().take(24).collect::<String>())
    } else {
        s.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_keys_round_trip() {
        for pq in [true, false] {
            let kp = KeyPair::generate(pq);
            let recips = parse_recipients(&kp.public).unwrap();
            assert_eq!(recips.len(), 1);
            let ids = load_identities_from_text(&kp.identity_file_contents("now")).unwrap();
            assert_eq!(ids.len(), 1);
        }
    }

    /// The apps decrypt with every saved key at once, as one identity file holding
    /// post-quantum and classic keys together.
    #[test]
    fn several_saved_keys_open_a_file_for_any_of_them() {
        use std::io::{Read, Write};

        let keys = [KeyPair::generate(true), KeyPair::generate(false)];
        let all: String = keys
            .iter()
            .map(|k| k.identity_file_contents("now"))
            .collect();
        for k in &keys {
            let mut sealed = Vec::new();
            let mut w = EncryptKey::Recipients(parse_recipients(&k.public).unwrap())
                .encryptor()
                .unwrap()
                .wrap_output(&mut sealed)
                .unwrap();
            w.write_all(b"hello").unwrap();
            w.finish().unwrap();

            let ids = load_identities_from_text(&all).unwrap();
            assert_eq!(ids.len(), 2);
            let mut out = Vec::new();
            age::Decryptor::new(&sealed[..])
                .unwrap()
                .decrypt(ids.iter().map(|i| i.as_ref() as &dyn Identity))
                .unwrap()
                .read_to_end(&mut out)
                .unwrap();
            assert_eq!(out, b"hello");
        }
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_recipients("hello").is_err());
        assert!(parse_recipients("# only a comment\n\n").is_err());
    }
}
