use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};

use deviceforge_core::{Chipset, DeviceDescriptor, Error, Platform, Result, ServiceMode};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

const BUILTIN: &str = include_str!("../../../data/devices.toml");
const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceDatabase {
    pub schema_version: u32,
    #[serde(default)]
    pub vendors: Vec<Vendor>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Vendor {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub devices: Vec<DeviceProfile>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceProfile {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub platform: Option<Platform>,
    #[serde(default)]
    pub chipset: Option<Chipset>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub usb: Vec<UsbRule>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UsbRule {
    pub vendor: HexU16,
    #[serde(default)]
    pub product: Option<HexU16>,
    #[serde(default)]
    pub product_from: Option<HexU16>,
    #[serde(default)]
    pub product_to: Option<HexU16>,
    #[serde(default)]
    pub interface: Option<InterfaceRule>,
    #[serde(default)]
    pub modes: Vec<ServiceMode>,
    #[serde(default)]
    pub confidence: Option<u8>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InterfaceRule {
    #[serde(default)]
    pub class: Option<HexU8>,
    #[serde(default)]
    pub subclass: Option<HexU8>,
    #[serde(default)]
    pub protocol: Option<HexU8>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceMatch {
    pub vendor_id: String,
    pub vendor_name: String,
    pub profile_id: String,
    pub profile_name: String,
    pub platform: Option<Platform>,
    pub chipset: Option<Chipset>,
    pub modes: Vec<ServiceMode>,
    pub confidence: u8,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ValidationIssue {
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DbStats {
    pub vendors: usize,
    pub profiles: usize,
    pub usb_rules: usize,
}

impl DeviceDatabase {
    pub fn builtin() -> Result<Self> {
        toml::from_str(BUILTIN).map_err(|error| {
            Error::Database(format!("the built-in device database is invalid: {error}"))
        })
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|source| Error::File {
            path: path.to_path_buf(),
            source,
        })?;
        toml::from_str(&text)
            .map_err(|error| Error::Database(format!("{}: {error}", path.display())))
    }

    /// Loads the embedded database and merges every `*.toml` overlay in
    /// alphabetical order.
    pub fn load_with_overlay(overlay_dir: Option<&Path>) -> Result<Self> {
        let mut database = Self::builtin()?;
        if let Some(directory) = overlay_dir {
            if directory.is_dir() {
                let mut files: Vec<PathBuf> = std::fs::read_dir(directory)?
                    .filter_map(|entry| entry.ok())
                    .map(|entry| entry.path())
                    .filter(|path| {
                        path.extension()
                            .and_then(|extension| extension.to_str())
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("toml"))
                    })
                    .collect();
                files.sort();
                for file in files {
                    database.merge(Self::from_path(file)?);
                }
            }
        }
        Ok(database)
    }

    pub fn merge(&mut self, other: Self) {
        for vendor in other.vendors {
            if let Some(existing) = self
                .vendors
                .iter_mut()
                .find(|candidate| candidate.id == vendor.id)
            {
                existing.devices.extend(vendor.devices);
                existing.aliases.extend(vendor.aliases);
            } else {
                self.vendors.push(vendor);
            }
        }
    }

    /// Returns the highest-scoring rule match.
    #[must_use]
    pub fn match_device(&self, device: &DeviceDescriptor) -> Option<DeviceMatch> {
        let mut best: Option<(u32, &Vendor, &DeviceProfile, &UsbRule)> = None;

        for vendor in &self.vendors {
            for profile in &vendor.devices {
                for rule in &profile.usb {
                    if let Some(score) = rule.score(device) {
                        let better = best
                            .as_ref()
                            .is_none_or(|(best_score, _, _, _)| score > *best_score);
                        if better {
                            best = Some((score, vendor, profile, rule));
                        }
                    }
                }
            }
        }

        best.map(|(_, vendor, profile, rule)| DeviceMatch {
            vendor_id: vendor.id.clone(),
            vendor_name: vendor.name.clone(),
            profile_id: profile.id.clone(),
            profile_name: profile.name.clone(),
            platform: profile.platform,
            chipset: profile.chipset,
            modes: rule.modes.clone(),
            confidence: rule.confidence.unwrap_or(50),
            note: rule.note.clone().or_else(|| profile.notes.clone()),
        })
    }

    /// Fallback for Android devices not yet listed in the database.
    #[must_use]
    pub fn generic_match(device: &DeviceDescriptor) -> Option<DeviceMatch> {
        let (profile_id, profile_name, mode) = if device.is_fastboot() {
            (
                "generic-fastboot",
                "Generic Android (fastboot)",
                ServiceMode::Fastboot,
            )
        } else if device.is_adb() {
            ("generic-adb", "Generic Android (ADB)", ServiceMode::Adb)
        } else {
            return None;
        };

        Some(DeviceMatch {
            vendor_id: "generic".into(),
            vendor_name: "Generic Android".into(),
            profile_id: profile_id.into(),
            profile_name: profile_name.into(),
            platform: Some(Platform::Android),
            chipset: None,
            modes: vec![mode],
            confidence: 40,
            note: Some("detected by USB interface; add the model to the database".into()),
        })
    }

    /// Returns the mobile vendor name for a VID when the database knows it.
    #[must_use]
    pub fn mobile_vendor_name(&self, vendor_id: u16) -> Option<&str> {
        self.vendors.iter().find_map(|vendor| {
            vendor
                .devices
                .iter()
                .any(|profile| profile.usb.iter().any(|rule| rule.vendor.0 == vendor_id))
                .then_some(vendor.name.as_str())
        })
    }

    /// Conservative MTP/PTP candidate.
    ///
    /// Only devices from vendors already present in the mobile database and
    /// exposing the standard Still Image/PTP interface are candidates. This
    /// keeps arbitrary cameras and host hardware out. The candidate is
    /// detection-only; it never implies ADB or fastboot availability.
    #[must_use]
    pub fn mtp_candidate(&self, device: &DeviceDescriptor) -> Option<DeviceMatch> {
        if !device.is_mtp() {
            return None;
        }
        // Apple PTP is not an Android MTP candidate. Apple support is limited
        // to DFU/recovery detection; presenting an iPhone as Android would be
        // misleading.
        if device.vendor_id == 0x05ac {
            return None;
        }
        let vendor_name = self.mobile_vendor_name(device.vendor_id)?;
        Some(DeviceMatch {
            vendor_id: "generic-mtp".into(),
            vendor_name: vendor_name.to_string(),
            profile_id: "generic-mtp".into(),
            profile_name: "Generic mobile (MTP)".into(),
            platform: Some(Platform::Android),
            chipset: None,
            modes: vec![ServiceMode::Mtp],
            confidence: 30,
            note: Some(
                "MTP/PTP mode detected; enable USB debugging for ADB and fastboot operations."
                    .into(),
            ),
        })
    }

    #[must_use]
    pub fn validate(&self) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();

        if self.schema_version != SCHEMA_VERSION {
            issues.push(issue(
                Severity::Error,
                format!(
                    "schema_version {} is not supported (expected {SCHEMA_VERSION})",
                    self.schema_version
                ),
            ));
        }

        let mut vendor_ids = HashSet::new();
        let mut profile_ids = HashSet::new();
        let mut exact_usb_ids: HashSet<(u16, Option<u16>)> = HashSet::new();

        for vendor in &self.vendors {
            if vendor.id.trim().is_empty() {
                issues.push(issue(Severity::Error, "a vendor has an empty id".into()));
            }
            if !vendor_ids.insert(vendor.id.clone()) {
                issues.push(issue(
                    Severity::Error,
                    format!("duplicate vendor id: {}", vendor.id),
                ));
            }

            for profile in &vendor.devices {
                if !profile_ids.insert(profile.id.clone()) {
                    issues.push(issue(
                        Severity::Error,
                        format!("duplicate profile id: {}", profile.id),
                    ));
                }
                if profile.usb.is_empty() {
                    issues.push(issue(
                        Severity::Warning,
                        format!("profile {} has no USB rules", profile.id),
                    ));
                }

                for rule in &profile.usb {
                    if rule.modes.is_empty() {
                        issues.push(issue(
                            Severity::Warning,
                            format!("rule without modes in {}", profile.id),
                        ));
                    }
                    if rule.product.is_some()
                        && (rule.product_from.is_some() || rule.product_to.is_some())
                    {
                        issues.push(issue(
                            Severity::Warning,
                            format!(
                                "{}: product and product_from/to are mutually exclusive; product wins",
                                profile.id
                            ),
                        ));
                    }
                    if let (Some(from), Some(to)) = (rule.product_from, rule.product_to) {
                        if from.0 > to.0 {
                            issues.push(issue(
                                Severity::Error,
                                format!(
                                    "{}: inverted product range {:04x}>{:04x}",
                                    profile.id, from.0, to.0
                                ),
                            ));
                        }
                    }
                    if let Some(product) = rule.product {
                        let key = (rule.vendor.0, Some(product.0));
                        if !exact_usb_ids.insert(key) {
                            issues.push(issue(
                                Severity::Warning,
                                format!(
                                    "VID:PID {:04x}:{:04x} appears in more than one profile",
                                    rule.vendor.0, product.0
                                ),
                            ));
                        }
                    }
                }
            }
        }

        if self.vendors.is_empty() {
            issues.push(issue(Severity::Error, "database has no vendors".into()));
        }

        issues
    }

    #[must_use]
    pub fn stats(&self) -> DbStats {
        let mut profiles = 0usize;
        let mut usb_rules = 0usize;
        for vendor in &self.vendors {
            profiles += vendor.devices.len();
            usb_rules += vendor
                .devices
                .iter()
                .map(|profile| profile.usb.len())
                .sum::<usize>();
        }
        DbStats {
            vendors: self.vendors.len(),
            profiles,
            usb_rules,
        }
    }
}

impl UsbRule {
    fn score(&self, device: &DeviceDescriptor) -> Option<u32> {
        if self.vendor.0 != device.vendor_id {
            return None;
        }

        let mut score = 10u32;
        match self.product {
            Some(product) => {
                if product.0 != device.product_id {
                    return None;
                }
                score += 65;
            }
            None => {
                if self.product_from.is_some() || self.product_to.is_some() {
                    if let Some(from) = self.product_from {
                        if device.product_id < from.0 {
                            return None;
                        }
                    }
                    if let Some(to) = self.product_to {
                        if device.product_id > to.0 {
                            return None;
                        }
                    }
                    score += 45;
                }
            }
        }

        if let Some(interface) = &self.interface {
            let matches = device.interfaces.iter().any(|candidate| {
                interface
                    .class
                    .is_none_or(|class| candidate.class_code == class.0)
                    && interface
                        .subclass
                        .is_none_or(|subclass| candidate.subclass_code == subclass.0)
                    && interface
                        .protocol
                        .is_none_or(|protocol| candidate.protocol_code == protocol.0)
            });
            if !matches {
                return None;
            }
            score += 20;
        }

        Some(score)
    }
}

fn issue(severity: Severity, message: String) -> ValidationIssue {
    ValidationIssue { severity, message }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HexU16(pub u16);

impl<'de> Deserialize<'de> for HexU16 {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(HexU16Visitor)
    }
}

struct HexU16Visitor;

impl Visitor<'_> for HexU16Visitor {
    type Value = HexU16;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a hexadecimal number such as \"0x04e8\" or an integer")
    }

    fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
    where
        E: de::Error,
    {
        parse_hex_u16(value).map(HexU16).map_err(E::custom)
    }

    fn visit_u64<E>(self, value: u64) -> std::result::Result<Self::Value, E>
    where
        E: de::Error,
    {
        u16::try_from(value)
            .map(HexU16)
            .map_err(|_| E::custom(format!("{value} does not fit in u16")))
    }

    fn visit_i64<E>(self, value: i64) -> std::result::Result<Self::Value, E>
    where
        E: de::Error,
    {
        u16::try_from(value)
            .map(HexU16)
            .map_err(|_| E::custom(format!("{value} does not fit in u16")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HexU8(pub u8);

impl<'de> Deserialize<'de> for HexU8 {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(HexU8Visitor)
    }
}

struct HexU8Visitor;

impl Visitor<'_> for HexU8Visitor {
    type Value = HexU8;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a hexadecimal number such as \"0xff\" or an integer")
    }

    fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
    where
        E: de::Error,
    {
        let parsed = parse_hex_u64(value).map_err(E::custom)?;
        u8::try_from(parsed)
            .map(HexU8)
            .map_err(|_| E::custom(format!("{value} does not fit in u8")))
    }

    fn visit_u64<E>(self, value: u64) -> std::result::Result<Self::Value, E>
    where
        E: de::Error,
    {
        u8::try_from(value)
            .map(HexU8)
            .map_err(|_| E::custom(format!("{value} does not fit in u8")))
    }

    fn visit_i64<E>(self, value: i64) -> std::result::Result<Self::Value, E>
    where
        E: de::Error,
    {
        u8::try_from(value)
            .map(HexU8)
            .map_err(|_| E::custom(format!("{value} does not fit in u8")))
    }
}

fn parse_hex_u16(value: &str) -> std::result::Result<u16, String> {
    let parsed = parse_hex_u64(value)?;
    u16::try_from(parsed).map_err(|_| format!("{value} does not fit in u16"))
}

fn parse_hex_u64(value: &str) -> std::result::Result<u64, String> {
    let trimmed = value.trim();
    let without_prefix = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    u64::from_str_radix(without_prefix, 16)
        .map_err(|_| format!("invalid hexadecimal value '{value}'"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_testing::{adb_device, device, fastboot_device, interface};

    #[test]
    fn builtin_database_is_valid() {
        let database = DeviceDatabase::builtin().unwrap();
        let errors: Vec<_> = database
            .validate()
            .into_iter()
            .filter(|issue| issue.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "errors: {errors:?}");
        assert!(database.stats().vendors >= 20);
    }

    #[test]
    fn matches_google_fastboot() {
        let database = DeviceDatabase::builtin().unwrap();
        let found = database
            .match_device(&fastboot_device(0x18d1, 0x4ee0))
            .expect("must match");
        assert_eq!(found.vendor_id, "google");
        assert!(found.modes.contains(&ServiceMode::Fastboot));
        assert!(found.confidence >= 90);
    }

    #[test]
    fn matches_qualcomm_edl() {
        let database = DeviceDatabase::builtin().unwrap();
        let found = database
            .match_device(&device(0x05c6, 0x9008, Vec::new()))
            .expect("must match");
        assert_eq!(found.chipset, Some(Chipset::Qualcomm));
        assert_eq!(found.modes, vec![ServiceMode::Edl]);
    }

    #[test]
    fn generic_fallback_uses_interface() {
        let adb = adb_device(0x9999, 0x0001);
        assert!(DeviceDatabase::builtin()
            .unwrap()
            .match_device(&adb)
            .is_none());
        let generic = DeviceDatabase::generic_match(&adb).unwrap();
        assert_eq!(generic.profile_id, "generic-adb");
    }

    #[test]
    fn mtp_candidate_requires_mobile_vendor_and_ptp_interface() {
        let database = DeviceDatabase::builtin().unwrap();
        let mtp = device(0x04e8, 0x9999, vec![interface(0x06, 0x01, 0x01)]);
        let candidate = database.mtp_candidate(&mtp).expect("known mobile vendor");
        assert_eq!(candidate.profile_id, "generic-mtp");
        assert_eq!(candidate.modes, vec![ServiceMode::Mtp]);
        assert!(!candidate.vendor_name.is_empty());

        let unknown_vendor = device(0x9999, 0x0001, vec![interface(0x06, 0x01, 0x01)]);
        assert!(database.mtp_candidate(&unknown_vendor).is_none());

        let webcam = device(0x04e8, 0x9999, vec![interface(0x0e, 0x01, 0x00)]);
        assert!(database.mtp_candidate(&webcam).is_none());

        let apple_ptp = device(0x05ac, 0x12a8, vec![interface(0x06, 0x01, 0x01)]);
        assert!(database.mtp_candidate(&apple_ptp).is_none());
    }

    #[test]
    fn mtp_candidate_is_discovered_as_relevant() {
        use crate::registry::default_registry;
        use crate::service::discover;

        let database = DeviceDatabase::builtin().unwrap();
        let registry = default_registry();
        let devices = discover(
            &database,
            &registry,
            vec![device(0x04e8, 0x9999, vec![interface(0x06, 0x01, 0x01)])],
        );
        assert_eq!(
            devices[0].profile.as_ref().unwrap().profile_id,
            "generic-mtp"
        );
        assert!(devices[0].is_relevant());
    }

    #[test]
    fn accepts_integer_ids_in_toml() {
        let database: DeviceDatabase = toml::from_str(
            r#"
schema_version = 1

[[vendors]]
id = "x"
name = "X"

[[vendors.devices]]
id = "x-adb"
name = "X ADB"
usb = [{ vendor = 4660, product = 22136, modes = ["adb"] }]
"#,
        )
        .unwrap();

        assert_eq!(
            database
                .match_device(&adb_device(0x1234, 0x5678))
                .unwrap()
                .profile_id,
            "x-adb"
        );
    }

    #[test]
    fn rejects_inverted_ranges() {
        let database: DeviceDatabase = toml::from_str(
            r#"
schema_version = 1

[[vendors]]
id = "x"
name = "X"

[[vendors.devices]]
id = "x-adb"
name = "X ADB"
usb = [{ vendor = "0x1234", product_from = "0x2000", product_to = "0x1000", modes = ["adb"] }]
"#,
        )
        .unwrap();

        assert!(database
            .validate()
            .iter()
            .any(|issue| issue.severity == Severity::Error));
    }
}
