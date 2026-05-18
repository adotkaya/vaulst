use crate::vault::Entry;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const AUTO_LOCK_TIMEOUT: Duration = Duration::from_secs(180);
const MASTER_VERIFY_TIMEOUT: Duration = Duration::from_secs(120);

pub struct Session {
    pub entries: Vec<Entry>,
    pub vault_key: Zeroizing<[u8; crate::crypto::KEY_SIZE]>,
    pub salt: [u8; crate::crypto::SALT_SIZE],
    last_activity: Instant,
    master_verified_at: Option<Instant>,
}

impl Session {
    pub fn new(
        entries: Vec<Entry>,
        vault_key: Zeroizing<[u8; crate::crypto::KEY_SIZE]>,
        salt: [u8; crate::crypto::SALT_SIZE],
    ) -> Self {
        Session {
            entries,
            vault_key,
            salt,
            last_activity: Instant::now(),
            master_verified_at: None,
        }
    }

    pub fn touch(&mut self) {
        self.last_activity = Instant::now();
    }

    pub fn is_locked(&self) -> bool {
        self.last_activity.elapsed() >= AUTO_LOCK_TIMEOUT
    }

    pub fn elapsed_since_activity(&self) -> Duration {
        self.last_activity.elapsed()
    }

    pub fn verify_master(&mut self) {
        self.master_verified_at = Some(Instant::now());
    }

    pub fn is_master_verified(&self) -> bool {
        match self.master_verified_at {
            Some(t) => t.elapsed() < MASTER_VERIFY_TIMEOUT,
            None => false,
        }
    }
}
