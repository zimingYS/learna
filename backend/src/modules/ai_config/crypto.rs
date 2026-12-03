//! 用户 AI 密钥的对称加密（AES-256-GCM）。
//!
//! 主密钥来自 `ENCRYPTION_MASTER_KEY`，经 SHA-256 派生为 32 字节密钥；每条密文
//! 使用独立随机 nonce，存储格式为 `base64(nonce || ciphertext || tag)`。
//! 明文密钥只在加解密瞬间存在于内存，不落库、不写日志、不进响应。

use aes_gcm::aead::{Aead, AeadCore, KeyInit, OsRng};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};

use crate::shared::{AppError, AppResult};

/// GCM 标准 nonce 长度
const NONCE_LEN: usize = 12;

fn derive_key(master: &str) -> AppResult<Key<Aes256Gcm>> {
    if master.trim().is_empty() {
        return Err(AppError::Unavailable(
            "服务端未配置加密主密钥（ENCRYPTION_MASTER_KEY）".to_string(),
        ));
    }
    let digest = Sha256::digest(master.as_bytes());
    Ok(*Key::<Aes256Gcm>::from_slice(&digest))
}

/// 加密明文密钥，返回可直接入库的 base64 字符串。
pub fn encrypt(master: &str, plaintext: &str) -> AppResult<String> {
    let key = derive_key(master)?;
    let cipher = Aes256Gcm::new(&key);
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, plaintext.as_bytes())
        .map_err(|_| AppError::Internal("加密 API Key 失败".to_string()))?;

    let mut combined = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    combined.extend_from_slice(nonce.as_slice());
    combined.extend_from_slice(&ciphertext);
    Ok(STANDARD.encode(combined))
}

/// 解密入库的 base64 密文。任何结构或认证失败都提示用户重新保存密钥，绝不回显密文。
pub fn decrypt(master: &str, encoded: &str) -> AppResult<String> {
    let key = derive_key(master)?;
    let raw = STANDARD
        .decode(encoded.trim())
        .map_err(|_| AppError::Internal("AI 配置密文损坏，请重新保存密钥".to_string()))?;
    if raw.len() <= NONCE_LEN {
        return Err(AppError::Internal(
            "AI 配置密文损坏，请重新保存密钥".to_string(),
        ));
    }
    let (nonce_bytes, ciphertext) = raw.split_at(NONCE_LEN);
    let cipher = Aes256Gcm::new(&key);
    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| AppError::Internal("AI 配置解密失败，请重新保存密钥".to_string()))?;
    String::from_utf8(plaintext).map_err(|_| AppError::Internal("AI 配置明文非法".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MASTER: &str = "test-master-key-please-change";

    #[test]
    fn roundtrip_returns_original() {
        let secret = "sk-abcdef1234567890";
        let cipher = encrypt(MASTER, secret).expect("加密应成功");
        assert_ne!(cipher, secret, "密文不得等于明文");
        assert_eq!(decrypt(MASTER, &cipher).expect("解密应成功"), secret);
    }

    #[test]
    fn ciphertext_is_randomized() {
        // 相同明文两次加密应产生不同密文（随机 nonce），否则可被指纹识别
        let a = encrypt(MASTER, "sk-same").expect("加密应成功");
        let b = encrypt(MASTER, "sk-same").expect("加密应成功");
        assert_ne!(a, b);
    }

    #[test]
    fn wrong_master_key_fails() {
        let cipher = encrypt(MASTER, "sk-secret").expect("加密应成功");
        assert!(decrypt("another-master", &cipher).is_err());
    }

    #[test]
    fn empty_master_key_is_rejected() {
        assert!(encrypt("", "sk-secret").is_err());
    }

    #[test]
    fn corrupted_ciphertext_is_rejected() {
        assert!(decrypt(MASTER, "not-base64!!").is_err());
    }
}
