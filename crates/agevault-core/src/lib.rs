//! The engine shared by the AgeVault desktop and mobile apps.
//!
//! Nothing here knows about a UI: every operation is blocking, reports progress
//! through [`jobs::Progress`] and can be cancelled from another thread.

pub mod archive;
pub mod crypto;
pub mod jobs;
pub mod passphrase;
