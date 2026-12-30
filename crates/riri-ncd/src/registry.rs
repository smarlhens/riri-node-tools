//! Registry packument client and parallel fetch.

use crate::{DeprecationSource, Packument, SourceError};
use std::collections::HashMap;
use std::sync::Mutex;

#[cfg(feature = "http")]
const ACCEPT_ABBREVIATED: &str = "application/vnd.npm.install-v1+json";
/// `next` takes 26 MB, past the 10 MB ureq stops at by default.
#[cfg(feature = "http")]
const MAX_BODY_BYTES: u64 = 256 * 1024 * 1024;
const CONCURRENCY: usize = 16;

/// `https://host/path/{name}` with the scoped-name slash percent-encoded.
#[must_use]
pub fn packument_url(registry: &str, name: &str) -> String {
    let encoded = name.replace('/', "%2F");
    format!("{}/{}", registry.trim_end_matches('/'), encoded)
}

/// Live registry-backed [`DeprecationSource`].
#[cfg(feature = "http")]
pub struct RegistryClient {
    agent: ureq::Agent,
    config: riri_common::NpmrcRegistryConfig,
    /// Overrides every scope when set (`--registry` flag).
    registry_override: Option<String>,
}

#[cfg(feature = "http")]
impl RegistryClient {
    #[must_use]
    pub fn new(
        config: riri_common::NpmrcRegistryConfig,
        registry_override: Option<String>,
    ) -> Self {
        Self {
            agent: ureq::Agent::new_with_defaults(),
            config,
            registry_override,
        }
    }

    fn registry_for(&self, name: &str) -> &str {
        self.registry_override.as_deref().map_or_else(
            || self.config.registry_for(name),
            |r| r.trim_end_matches('/'),
        )
    }
}

/// Offline [`DeprecationSource`] reading `{dir}/{name}.json`, behind a
/// `file://` registry URL.
pub struct FileRegistry {
    dir: std::path::PathBuf,
}

impl FileRegistry {
    #[must_use]
    pub fn new(dir: impl Into<std::path::PathBuf>) -> Self {
        Self { dir: dir.into() }
    }
}

impl DeprecationSource for FileRegistry {
    fn packument(&self, name: &str) -> Result<Option<Packument>, SourceError> {
        let path = self.dir.join(format!("{name}.json"));
        match std::fs::read_to_string(&path) {
            Ok(body) => serde_json::from_str(&body)
                .map(Some)
                .map_err(|e| SourceError::Request {
                    name: name.to_string(),
                    detail: format!("invalid packument: {e}"),
                }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(SourceError::Request {
                name: name.to_string(),
                detail: e.to_string(),
            }),
        }
    }
}

#[cfg(feature = "http")]
impl DeprecationSource for RegistryClient {
    fn packument(&self, name: &str) -> Result<Option<Packument>, SourceError> {
        let registry = self.registry_for(name);
        if let Some(dir) = registry.strip_prefix("file://") {
            return FileRegistry::new(dir).packument(name);
        }
        let url = packument_url(registry, name);
        let mut req = self.agent.get(&url).header("accept", ACCEPT_ABBREVIATED);
        if let Some(token) = self.config.token_for(registry) {
            req = req.header("authorization", &format!("Bearer {token}"));
        }
        match req.call() {
            Ok(mut res) => {
                let body = res
                    .body_mut()
                    .with_config()
                    .limit(MAX_BODY_BYTES)
                    .read_to_string()
                    .map_err(|e| SourceError::Request {
                        name: name.to_string(),
                        detail: e.to_string(),
                    })?;
                serde_json::from_str(&body)
                    .map(Some)
                    .map_err(|e| SourceError::Request {
                        name: name.to_string(),
                        detail: format!("invalid packument: {e}"),
                    })
            }
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(e) => Err(SourceError::Request {
                name: name.to_string(),
                detail: e.to_string(),
            }),
        }
    }
}

/// Fetch all names concurrently. Unknown packages are omitted from the map;
/// hard failures are collected so the caller can abort with context.
#[must_use]
pub fn fetch_all(
    source: &dyn DeprecationSource,
    names: &[String],
) -> (HashMap<String, Packument>, Vec<SourceError>) {
    let queue = Mutex::new(names.to_vec());
    let results = Mutex::new(HashMap::new());
    let errors = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..CONCURRENCY.min(names.len().max(1)) {
            s.spawn(|| {
                loop {
                    let Some(name) = queue.lock().map_or(None, |mut q| q.pop()) else {
                        return;
                    };
                    match source.packument(&name) {
                        Ok(Some(p)) => {
                            if let Ok(mut r) = results.lock() {
                                r.insert(name, p);
                            }
                        }
                        Ok(None) => tracing::debug!(
                            target: "riri_ncd::registry",
                            package = %name,
                            "not found on registry"
                        ),
                        Err(e) => {
                            if let Ok(mut errs) = errors.lock() {
                                errs.push(e);
                            }
                        }
                    }
                }
            });
        }
    });
    (
        results.into_inner().unwrap_or_default(),
        errors.into_inner().unwrap_or_default(),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn packument_url_encodes_scoped_names() {
        assert_eq!(
            packument_url("https://registry.npmjs.org", "@scope/name"),
            "https://registry.npmjs.org/@scope%2Fname"
        );
        assert_eq!(
            packument_url("https://r.example.com/npm", "lodash"),
            "https://r.example.com/npm/lodash"
        );
    }

    /// Writes `{dir}/foo.json` and `{dir}/@scope/pkg.json`.
    fn fixture_registry() -> tempfile::TempDir {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("foo.json"),
            r#"{"dist-tags": {"latest": "1.0.0"}, "versions": {"1.0.0": {}}}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.path().join("@scope")).unwrap();
        std::fs::write(
            dir.path().join("@scope/pkg.json"),
            r#"{"dist-tags": {"latest": "2.0.0"}, "versions": {"2.0.0": {}}}"#,
        )
        .unwrap();
        dir
    }

    #[test]
    fn file_registry_reads_local_packuments() {
        let dir = fixture_registry();
        let source = FileRegistry::new(dir.path());
        assert_eq!(
            source.packument("foo").unwrap().unwrap().latest(),
            Some("1.0.0")
        );
        // A scoped name nests instead of percent-encoding.
        assert_eq!(
            source.packument("@scope/pkg").unwrap().unwrap().latest(),
            Some("2.0.0")
        );
        // Absent file behaves like a registry 404.
        assert!(source.packument("missing").unwrap().is_none());
    }

    #[test]
    fn file_registry_rejects_invalid_packuments() {
        let dir = tempfile::TempDir::new().unwrap();
        std::fs::write(dir.path().join("bad.json"), "not json").unwrap();
        let error = FileRegistry::new(dir.path()).packument("bad").unwrap_err();
        assert!(error.to_string().contains("invalid packument"));
    }

    #[cfg(feature = "http")]
    #[test]
    fn file_url_registry_routes_to_the_file_source() {
        let dir = fixture_registry();
        let client = RegistryClient::new(
            riri_common::NpmrcRegistryConfig::default(),
            Some(format!("file://{}", dir.path().display())),
        );
        let packument = client.packument("foo").unwrap().unwrap();
        assert_eq!(packument.latest(), Some("1.0.0"));
        assert!(client.packument("missing").unwrap().is_none());
    }

    #[cfg(feature = "http")]
    #[test]
    fn reads_a_packument_over_ureq_default_limit() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let registry = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 4096]).unwrap();
            let body = format!(
                r#"{{"versions": {{"1.0.0": {{}}}}, "padding": "{}"}}"#,
                "x".repeat(11 * 1024 * 1024)
            );
            // The client hangs up early when it refuses the size.
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        });
        let client =
            RegistryClient::new(riri_common::NpmrcRegistryConfig::default(), Some(registry));
        let packument = client.packument("foo").unwrap().unwrap();
        assert!(packument.versions.contains_key("1.0.0"));
        server.join().unwrap();
    }

    #[test]
    fn fetch_all_collects_results_and_reports_failures() {
        struct Stub;
        impl DeprecationSource for Stub {
            fn packument(&self, name: &str) -> Result<Option<Packument>, SourceError> {
                match name {
                    "missing" => Ok(None),
                    "broken" => Err(SourceError::Request {
                        name: name.into(),
                        detail: "boom".into(),
                    }),
                    _ => Ok(Some(Packument::default())),
                }
            }
        }
        let names: Vec<String> = vec!["a".into(), "missing".into(), "broken".into()];
        let (map, errors) = fetch_all(&Stub, &names);
        assert!(map.contains_key("a"));
        assert!(!map.contains_key("missing"));
        assert_eq!(errors.len(), 1);
    }
}
