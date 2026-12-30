// SPDX-License-Identifier: GPL-3.0-only

//! The keys in the system keyring (MET-005), on macOS (PORT-007): generic
//! passwords of the user's keychain, under the service `nikomiru`.

use nikomiru_core::secrets::SecretStore;
use security_framework::item::{ItemClass, ItemSearchOptions, Limit};
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};

/// The service of this application's passwords.
const SERVICE: &str = "nikomiru";

/// `errSecItemNotFound`.
const NOT_FOUND: i32 = -25300;

/// The keychain of this user.
#[derive(Debug, Default)]
pub struct SystemKeyring;

impl SecretStore for SystemKeyring {
    fn names(&self) -> Result<Vec<String>, String> {
        let found = ItemSearchOptions::new()
            .class(ItemClass::generic_password())
            .service(SERVICE)
            .load_attributes(true)
            .limit(Limit::All)
            .search();
        match found {
            Ok(items) => Ok(items
                .iter()
                .filter_map(|item| item.simplify_dict()?.remove("acct"))
                .collect()),
            Err(e) if e.code() == NOT_FOUND => Ok(Vec::new()),
            Err(e) => Err(e.to_string()),
        }
    }

    fn get(&self, name: &str) -> Result<Option<String>, String> {
        match get_generic_password(SERVICE, name) {
            Ok(value) => Ok(Some(String::from_utf8_lossy(&value).into_owned())),
            Err(e) if e.code() == NOT_FOUND => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    fn set(&self, name: &str, value: &str) -> Result<(), String> {
        set_generic_password(SERVICE, name, value.as_bytes()).map_err(|e| e.to_string())
    }

    fn remove(&self, name: &str) -> Result<(), String> {
        match delete_generic_password(SERVICE, name) {
            Ok(()) => Ok(()),
            Err(e) if e.code() == NOT_FOUND => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // T-MET-005 on macOS: a key written, read, listed and removed
    #[test]
    #[ignore = "L7: writes into the user's keychain"]
    fn l7_a_key_goes_in_and_out_of_the_keychain() {
        let store = SystemKeyring;
        let name = format!("test-{}", std::process::id());
        store.set(&name, "s3cret ✓").unwrap();
        assert_eq!(store.get(&name).unwrap().as_deref(), Some("s3cret ✓"));
        assert!(store.names().unwrap().contains(&name));
        store.remove(&name).unwrap();
        assert_eq!(store.get(&name).unwrap(), None);
        store.remove(&name).unwrap();
    }
}
