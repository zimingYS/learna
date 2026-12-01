use crate::infrastructure::storage::traits::{ObjectMetadata, Storage};
use crate::shared::{AppError, AppResult};
use std::path::{Component, Path, PathBuf};
use uuid::Uuid;

pub struct LocalStorage {
    pub root_dir: PathBuf,
}

impl LocalStorage {
    pub fn new(root_dir: PathBuf) -> Self {
        Self { root_dir }
    }

    /// 把业务侧传入的存储键解析到根目录下。
    ///
    /// 只接受相对路径形式的普通路径段：拒绝绝对路径、`..`、反斜杠与盘符，
    /// 避免 Windows 下 `a\b`、`C:stream` 这类写法绕过根目录边界。
    fn resolve(&self, key: &str) -> AppResult<PathBuf> {
        if key.is_empty() {
            return Err(AppError::Internal("storage key is empty".into()));
        }
        if key.contains('\\') || key.contains(':') || key.contains('\0') {
            return Err(AppError::Internal(format!("invalid storage key: {key}")));
        }

        let path = Path::new(key);
        if path.is_absolute()
            || path
                .components()
                .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Err(AppError::Internal(format!("invalid storage key: {key}")));
        }

        Ok(self.root_dir.join(path))
    }
}

impl Storage for LocalStorage {
    async fn put(&self, key: &str, data: Vec<u8>) -> AppResult<String> {
        let path = self.resolve(key)?;
        let key = key.to_string();

        tokio::task::spawn_blocking(move || -> AppResult<String> {
            let parent = path
                .parent()
                .ok_or_else(|| AppError::Internal("storage path has no parent".into()))?;
            std::fs::create_dir_all(parent)
                .map_err(|e| AppError::Internal(format!("create storage dir: {e}")))?;

            let file_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| AppError::Internal("storage key has no file name".into()))?;
            let temp_path = parent.join(format!(".{file_name}.{}.tmp", Uuid::new_v4()));

            if let Err(e) = std::fs::write(&temp_path, &data) {
                let _ = std::fs::remove_file(&temp_path);
                return Err(AppError::Internal(format!("write storage object: {e}")));
            }

            // Windows 的 rename 不能覆盖已存在的目标文件，先删旧文件再提交。
            if path.exists()
                && let Err(e) = std::fs::remove_file(&path)
            {
                let _ = std::fs::remove_file(&temp_path);
                return Err(AppError::Internal(format!("replace storage object: {e}")));
            }

            if let Err(e) = std::fs::rename(&temp_path, &path) {
                let _ = std::fs::remove_file(&temp_path);
                return Err(AppError::Internal(format!("commit storage object: {e}")));
            }

            Ok(key)
        })
        .await
        .map_err(|e| AppError::Internal(format!("storage put task: {e}")))?
    }

    async fn get(&self, key: &str) -> AppResult<Vec<u8>> {
        let path = self.resolve(key)?;
        let key = key.to_string();

        tokio::task::spawn_blocking(move || {
            std::fs::read(&path).map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => {
                    AppError::Internal(format!("storage object not found: {key}"))
                }
                _ => AppError::Internal(format!("read storage object: {e}")),
            })
        })
        .await
        .map_err(|e| AppError::Internal(format!("storage get task: {e}")))?
    }

    async fn delete(&self, key: &str) -> AppResult<()> {
        let path = self.resolve(key)?;

        tokio::task::spawn_blocking(move || match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(AppError::Internal(format!("delete storage object: {e}"))),
        })
        .await
        .map_err(|e| AppError::Internal(format!("storage delete task: {e}")))?
    }

    async fn exists(&self, key: &str) -> AppResult<bool> {
        let path = self.resolve(key)?;

        tokio::task::spawn_blocking(move || path.is_file())
            .await
            .map_err(|e| AppError::Internal(format!("storage exists task: {e}")))
    }

    async fn metadata(&self, key: &str) -> AppResult<ObjectMetadata> {
        let path = self.resolve(key)?;
        let key = key.to_string();

        tokio::task::spawn_blocking(move || {
            let metadata = std::fs::metadata(&path).map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => {
                    AppError::Internal(format!("storage object not found: {key}"))
                }
                _ => AppError::Internal(format!("read storage metadata: {e}")),
            })?;

            Ok(ObjectMetadata {
                size: metadata.len(),
                content_type: None,
            })
        })
        .await
        .map_err(|e| AppError::Internal(format!("storage metadata task: {e}")))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_storage() -> (LocalStorage, PathBuf) {
        let root = std::env::temp_dir().join(format!("learna-storage-{}", Uuid::new_v4()));
        (LocalStorage::new(root.clone()), root)
    }

    #[tokio::test]
    async fn put_get_exists_metadata_delete_roundtrip() {
        let (storage, root) = temp_storage();
        let key = "artifacts/2026/demo.txt";

        assert_eq!(storage.put(key, b"hello".to_vec()).await.unwrap(), key);
        assert!(storage.exists(key).await.unwrap());
        assert_eq!(storage.get(key).await.unwrap(), b"hello");
        assert_eq!(storage.metadata(key).await.unwrap().size, 5);

        storage.delete(key).await.unwrap();
        assert!(!storage.exists(key).await.unwrap());

        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn put_overwrites_existing_object() {
        let (storage, root) = temp_storage();
        let key = "notes.txt";

        storage.put(key, b"first".to_vec()).await.unwrap();
        storage.put(key, b"second".to_vec()).await.unwrap();

        assert_eq!(storage.get(key).await.unwrap(), b"second");

        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn delete_missing_object_is_idempotent() {
        let (storage, root) = temp_storage();

        storage.delete("missing.txt").await.unwrap();
        storage.delete("missing.txt").await.unwrap();

        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn rejects_keys_outside_root() {
        let (storage, root) = temp_storage();

        for key in [
            "",
            "../escape.txt",
            "a/../../escape.txt",
            "/absolute.txt",
            "a\\b.txt",
            "C:stream.txt",
            "./relative.txt",
        ] {
            assert!(
                storage.put(key, b"x".to_vec()).await.is_err(),
                "{key} 应被拒绝"
            );
        }

        let _ = std::fs::remove_dir_all(root);
    }
}
