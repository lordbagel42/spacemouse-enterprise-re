use crate::error::{Error, Result};
use crate::NL_ADDR_STR;
use rcgen::{
    BasicConstraints, CertificateParams, CidrSubnet, DnType, ExtendedKeyUsagePurpose,
    GeneralSubtree, IsCa, Issuer, KeyPair, KeyUsagePurpose, NameConstraints, SanType,
};
use std::io::Write as _;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};

/// The name shown in trust stores. Must match between install and uninstall.
pub const CA_NICKNAME: &str = "smnld Local CA";

/// A generated CA and the leaf it signed.
#[derive(Debug, Clone, PartialEq)]
pub struct CaBundle {
    pub ca_pem: String,
    pub ca_key_pem: String,
    pub leaf_pem: String,
    pub leaf_key_pem: String,
}

/// Where keys and certificates live. Honours `XDG_DATA_HOME`.
pub fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_DATA_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("smnld");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/smnld")
}

/// Generate a CA constrained to the loopback address, and a leaf signed by it.
///
/// The name constraint is the one place this improves on 3Dconnexion's Windows
/// installer, whose CA can sign for any name. NSS honours name constraints, so it
/// costs nothing in compatibility and bounds a key leak to `127.51.68.120`.
pub fn generate() -> Result<CaBundle> {
    let addr: Ipv4Addr = NL_ADDR_STR
        .parse()
        .map_err(|e| Error::Cert(format!("bad loopback address: {e}")))?;
    let o = addr.octets();

    let ca_key = KeyPair::generate().map_err(|e| Error::Cert(e.to_string()))?;
    let mut ca_params =
        CertificateParams::new(Vec::<String>::new()).map_err(|e| Error::Cert(e.to_string()))?;
    ca_params
        .distinguished_name
        .push(DnType::CommonName, CA_NICKNAME);
    ca_params
        .distinguished_name
        .push(DnType::OrganizationName, "smnld");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    ca_params.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];
    ca_params.name_constraints = Some(NameConstraints {
        permitted_subtrees: vec![
            GeneralSubtree::IpAddress(CidrSubnet::V4(o, [255, 255, 255, 255])),
            GeneralSubtree::DnsName(NL_ADDR_STR.into()),
        ],
        excluded_subtrees: Vec::new(),
    });
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .map_err(|e| Error::Cert(e.to_string()))?;

    let leaf_key = KeyPair::generate().map_err(|e| Error::Cert(e.to_string()))?;
    let mut leaf_params =
        CertificateParams::new(Vec::<String>::new()).map_err(|e| Error::Cert(e.to_string()))?;
    leaf_params
        .distinguished_name
        .push(DnType::CommonName, NL_ADDR_STR);
    // Both forms, exactly as 3Dconnexion's own leaf carries them: a browser may
    // match either depending on how the URL was written.
    leaf_params.subject_alt_names = vec![
        SanType::IpAddress(IpAddr::V4(addr)),
        SanType::DnsName(
            NL_ADDR_STR
                .try_into()
                .map_err(|e| Error::Cert(format!("bad dns san: {e}")))?,
        ),
    ];
    // A bare leaf (SAN only) fails strict RFC 5280 verifiers (Python 3.14's TLS
    // stack rejects it as "Missing Authority Key Identifier") and Chrome/NSS
    // additionally require serverAuth EKU on a TLS server certificate. curl's
    // leniency here hid the defect; strict verifiers do not share it.
    leaf_params.is_ca = IsCa::ExplicitNoCa;
    leaf_params.use_authority_key_identifier_extension = true;
    leaf_params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyEncipherment,
    ];
    leaf_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    let issuer = Issuer::from_params(&ca_params, &ca_key);
    let leaf_cert = leaf_params
        .signed_by(&leaf_key, &issuer)
        .map_err(|e| Error::Cert(e.to_string()))?;

    Ok(CaBundle {
        ca_pem: ca_cert.pem(),
        ca_key_pem: ca_key.serialize_pem(),
        leaf_pem: leaf_cert.pem(),
        leaf_key_pem: leaf_key.serialize_pem(),
    })
}

impl CaBundle {
    pub fn write_to(&self, dir: &Path) -> Result<()> {
        std::fs::create_dir_all(dir)?;
        write_public(dir.join("ca.pem"), &self.ca_pem)?;
        write_public(dir.join("leaf.pem"), &self.leaf_pem)?;
        write_private(dir.join("ca.key.pem"), &self.ca_key_pem)?;
        write_private(dir.join("leaf.key.pem"), &self.leaf_key_pem)?;
        Ok(())
    }

    pub fn read_from(dir: &Path) -> Result<CaBundle> {
        Ok(CaBundle {
            ca_pem: std::fs::read_to_string(dir.join("ca.pem"))?,
            ca_key_pem: std::fs::read_to_string(dir.join("ca.key.pem"))?,
            leaf_pem: std::fs::read_to_string(dir.join("leaf.pem"))?,
            leaf_key_pem: std::fs::read_to_string(dir.join("leaf.key.pem"))?,
        })
    }

    pub fn exists_in(dir: &Path) -> bool {
        ["ca.pem", "ca.key.pem", "leaf.pem", "leaf.key.pem"]
            .iter()
            .all(|f| dir.join(f).exists())
    }
}

/// Read the bundle if it is already there, otherwise make one. Returns whether it
/// was newly generated — regenerating silently would invalidate installed trust.
pub fn load_or_generate(dir: &Path) -> Result<(CaBundle, bool)> {
    if CaBundle::exists_in(dir) {
        return Ok((CaBundle::read_from(dir)?, false));
    }
    let b = generate()?;
    b.write_to(dir)?;
    Ok((b, true))
}

fn write_public(path: PathBuf, contents: &str) -> Result<()> {
    std::fs::write(&path, contents)?;
    set_mode(&path, 0o644)
}

fn write_private(path: PathBuf, contents: &str) -> Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    // Set the restrictive mode AT CREATION so the key is never briefly
    // world/group-readable at the process default mode (TOCTOU: a local user
    // could otherwise race the daemon's first run and read the CA private key).
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&path)?;
    f.write_all(contents.as_bytes())?;
    drop(f);
    // `.mode()` above only governs newly-created files; if the file already
    // existed from an earlier run at a looser mode, tighten it explicitly too.
    // Belt and braces — there must be no window at anything looser than 0600.
    set_mode(&path, 0o600)
}

fn set_mode(path: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
    Ok(())
}

/// Strip PEM armour and base64-decode. Used by the tests to inspect DER without
/// pulling in an X.509 parser.
#[cfg(test)]
pub(crate) fn pem_to_der(pem: &str) -> Vec<u8> {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let body: String = pem
        .lines()
        .filter(|l| !l.starts_with("-----"))
        .collect::<Vec<_>>()
        .join("");
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0;
    for ch in body.bytes() {
        if ch == b'=' {
            break;
        }
        let Some(v) = T.iter().position(|&t| t == ch) else {
            continue;
        };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produces_four_pem_blocks() {
        let b = generate().expect("generate");
        assert!(b.ca_pem.starts_with("-----BEGIN CERTIFICATE-----"));
        assert!(b.leaf_pem.starts_with("-----BEGIN CERTIFICATE-----"));
        assert!(b.ca_key_pem.contains("PRIVATE KEY"));
        assert!(b.leaf_key_pem.contains("PRIVATE KEY"));
        assert_ne!(b.ca_pem, b.leaf_pem);
    }

    #[test]
    fn the_leaf_parses_and_carries_both_san_forms() {
        let b = generate().expect("generate");
        let der = pem_to_der(&b.leaf_pem);
        // The IP appears as a 4-byte iPAddress and the DNS as ASCII text.
        assert!(
            der.windows(4).any(|w| w == [127, 51, 68, 120]),
            "no iPAddress SAN"
        );
        assert!(
            der.windows(13).any(|w| w == b"127.51.68.120"),
            "no dNSName SAN"
        );
    }

    #[test]
    fn the_ca_is_a_ca_and_the_leaf_is_not() {
        let b = generate().expect("generate");
        // Basic Constraints OID 2.5.29.19 = 55 1d 13; CA:TRUE encodes 01 01 ff.
        let ca = pem_to_der(&b.ca_pem);
        assert!(
            ca.windows(3).any(|w| w == [0x55, 0x1d, 0x13]),
            "CA has no basicConstraints"
        );
        assert!(ca.windows(3).any(|w| w == [0x01, 0x01, 0xff]), "CA:TRUE absent");
    }

    #[test]
    fn the_ca_carries_a_name_constraint() {
        let b = generate().expect("generate");
        // Name Constraints OID 2.5.29.30 = 55 1d 1e.
        let ca = pem_to_der(&b.ca_pem);
        assert!(
            ca.windows(3).any(|w| w == [0x55, 0x1d, 0x1e]),
            "CA is unconstrained — a leaked key could sign for any host"
        );
    }

    #[test]
    fn the_leaf_carries_authority_key_id_and_server_auth_eku() {
        let b = generate().expect("generate");
        let leaf = pem_to_der(&b.leaf_pem);
        // Authority Key Identifier OID 2.5.29.35 = 55 1d 23. Strict verifiers
        // (e.g. Python 3.14's ssl module) reject a leaf without this — it is
        // the link back to the CA's Subject Key Identifier.
        assert!(
            leaf.windows(3).any(|w| w == [0x55, 0x1d, 0x23]),
            "leaf has no Authority Key Identifier — strict verifiers will reject it"
        );
        // Extended Key Usage OID 1.3.6.1.5.5.7.3.1 (serverAuth) =
        // 2b 06 01 05 05 07 03 01. Chrome and NSS check this on TLS server certs.
        assert!(
            leaf.windows(8)
                .any(|w| w == [0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01]),
            "leaf has no serverAuth EKU — browsers will reject it as a TLS server cert"
        );
    }

    #[test]
    fn round_trips_through_a_directory_with_tight_key_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("smnld-cert-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let b = generate().unwrap();
        b.write_to(&dir).unwrap();

        let mode_of = |name: &str| {
            std::fs::metadata(dir.join(name))
                .unwrap()
                .permissions()
                .mode()
                & 0o777
        };
        assert_eq!(mode_of("ca.key.pem"), 0o600, "CA private key is readable by others");
        assert_eq!(mode_of("leaf.key.pem"), 0o600, "leaf private key is readable by others");
        assert_eq!(mode_of("ca.pem"), 0o644, "CA cert has the wrong mode");
        assert_eq!(mode_of("leaf.pem"), 0o644, "leaf cert has the wrong mode");

        let back = CaBundle::read_from(&dir).unwrap();
        assert_eq!(back.ca_pem, b.ca_pem);
        assert_eq!(back.leaf_key_pem, b.leaf_key_pem);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn load_or_generate_is_stable_on_the_second_call() {
        let dir = std::env::temp_dir().join(format!("smnld-cert2-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let (first, made) = load_or_generate(&dir).unwrap();
        assert!(made, "first call should generate");
        let (second, made_again) = load_or_generate(&dir).unwrap();
        assert!(!made_again, "second call regenerated — trust would break");
        assert_eq!(first.ca_pem, second.ca_pem);
        std::fs::remove_dir_all(&dir).ok();
    }
}
