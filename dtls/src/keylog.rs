use rustls::{KeyLog, KeyLogFile};
use std::sync::{Arc, OnceLock};

static KEYLOG: OnceLock<Arc<dyn KeyLog>> = OnceLock::new();

fn get_keylog() -> Arc<dyn KeyLog> {
    KEYLOG.get_or_init(|| Arc::new(KeyLogFile::new())).clone()
}

pub fn log_client_random_master_secret(client_random: &[u8], master_secret: &[u8]) {
    // TLS 1.2 semantics: label is "CLIENT_RANDOM"
    get_keylog().log(
        "CLIENT_RANDOM",
        client_random,
        master_secret,
    );
}