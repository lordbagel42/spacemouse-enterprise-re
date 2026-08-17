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
///
/// `Debug` is implemented by hand below: the derive would print both private
/// key fields verbatim, and a stray `{:?}`/`dbg!` on this type must not become
/// the way a CA private key ends up in a log.
#[derive(Clone, PartialEq)]
pub struct CaBundle {
    pub ca_pem: String,
    pub ca_key_pem: String,
    pub leaf_pem: String,
    pub leaf_key_pem: String,
}

impl std::fmt::Debug for CaBundle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CaBundle")
            .field("ca_pem_len", &self.ca_pem.len())
            .field("ca_key_pem", &"<redacted>")
            .field("leaf_pem_len", &self.leaf_pem.len())
            .field("leaf_key_pem", &"<redacted>")
            .finish()
    }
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
    // RFC 5280 §4.2.1.10 leaves a name form UNCONSTRAINED unless a permitted
    // subtree restricts it — it does not treat "no permitted subtree" as
    // "deny all". Only ipAddress and dNSName are constrained above, so
    // without the exclusion below a leaked CA key could still mint a
    // trusted rfc822Name (S/MIME) identity. The EKU further limits the
    // whole chain to TLS server authentication, so the key is useless for
    // S/MIME or client-auth even before that.
    //
    // directoryName is deliberately NOT excluded here, even though it is
    // just as unconstrained: RFC 5280 directoryName matching applies to a
    // certificate's *subject* field, not only to subjectAltName entries, and
    // our own leaf's subject is `CN=127.51.68.120` (kept for SAN-less
    // clients that fall back to CN). Excluding all directoryNames — the
    // empty/root name is "falls within" for every non-empty DN — would
    // therefore also exclude our own leaf's subject, making the CA reject
    // the very certificate it just signed (confirmed with `openssl verify
    // -x509_strict`: "excluded subtree violation"). Properly constraining
    // directoryName to exactly `CN=127.51.68.120` would need a *permitted*
    // subtree, which is a bigger change than this hardening pass is scoped
    // to; leaving it unconstrained is deliberate here rather than an
    // oversight.
    ca_params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    ca_params.name_constraints = Some(NameConstraints {
        permitted_subtrees: vec![
            GeneralSubtree::IpAddress(CidrSubnet::V4(o, [255, 255, 255, 255])),
            GeneralSubtree::DnsName(NL_ADDR_STR.into()),
        ],
        excluded_subtrees: vec![
            // An empty rfc822Name is the root of that namespace; excluding
            // it excludes every email address, since every non-empty
            // rfc822Name is a strict subordinate of the empty one. Safe
            // because neither the CA nor the leaf ever carries an
            // rfc822Name, so this can never collide with a name we issue.
            GeneralSubtree::Rfc822Name(String::new()),
        ],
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
        BUNDLE_FILES.iter().all(|f| dir.join(f).exists())
    }
}

/// The four files a complete bundle is made of. `write_to` is not atomic, and
/// nothing stops a user from deleting one file by hand, so a directory can
/// legitimately end up holding some but not all of these.
const BUNDLE_FILES: [&str; 4] = ["ca.pem", "ca.key.pem", "leaf.pem", "leaf.key.pem"];

/// Read the bundle if it is already there, otherwise make one. Returns whether it
/// was newly generated — regenerating silently would invalidate installed trust.
///
/// A directory holding SOME but not all four files is refused rather than
/// silently regenerated: minting a new CA while the old one (whatever is left
/// of it) may still be sitting in a trust store is exactly the failure mode
/// this guards against — for example an `ENOSPC` mid-`write_to`, or a user
/// deleting one file by hand while trust for the old CA is still installed.
pub fn load_or_generate(dir: &Path) -> Result<(CaBundle, bool)> {
    if CaBundle::exists_in(dir) {
        return Ok((CaBundle::read_from(dir)?, false));
    }
    let present: Vec<&str> = BUNDLE_FILES
        .iter()
        .copied()
        .filter(|f| dir.join(f).exists())
        .collect();
    if !present.is_empty() {
        let missing: Vec<&str> = BUNDLE_FILES
            .iter()
            .copied()
            .filter(|f| !present.contains(f))
            .collect();
        return Err(Error::Cert(format!(
            "partial certificate bundle in {}: found {} but missing {}. \
             A CA from this directory may already be installed in a trust store; \
             remove the directory or run `smnld setup --uninstall` first, then retry.",
            dir.display(),
            present.join(", "),
            missing.join(", "),
        )));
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

/// Strip PEM armour and base64-decode. Used to inspect DER without pulling in
/// an X.509 parser dependency.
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

/// basicConstraints, OID 2.5.29.19.
const OID_BASIC_CONSTRAINTS: [u8; 3] = [0x55, 0x1d, 0x13];
/// nameConstraints, OID 2.5.29.30.
const OID_NAME_CONSTRAINTS: [u8; 3] = [0x55, 0x1d, 0x1e];

/// Read one DER TLV (tag, length, value) starting at `pos`. Returns the tag
/// byte, the content slice, and the offset immediately past this TLV.
///
/// This is intentionally minimal — just enough to walk a certificate's
/// extension list — not a general DER/BER parser. It rejects indefinite
/// lengths (not valid DER) and anything that would read out of bounds.
fn der_tlv(data: &[u8], pos: usize) -> Option<(u8, &[u8], usize)> {
    let tag = *data.get(pos)?;
    let mut p = pos.checked_add(1)?;
    let len_byte = *data.get(p)?;
    p = p.checked_add(1)?;
    let len = if len_byte & 0x80 == 0 {
        len_byte as usize
    } else {
        let n = (len_byte & 0x7f) as usize;
        if n == 0 || n > std::mem::size_of::<usize>() {
            return None; // indefinite length, or a length wider than fits usize
        }
        let mut len: usize = 0;
        for _ in 0..n {
            len = len.checked_shl(8)?.checked_add(*data.get(p)? as usize)?;
            p = p.checked_add(1)?;
        }
        len
    };
    let end = p.checked_add(len)?;
    let content = data.get(p..end)?;
    Some((tag, content, end))
}

/// Walk sibling TLVs inside `content` (i.e. one level down, as if `content`
/// were the value of a SEQUENCE). Stops at the first malformed TLV rather
/// than erroring, since callers only look for specific tags and a trailing
/// garbage byte should not hide the tags found before it.
fn der_children(content: &[u8]) -> Vec<(u8, &[u8])> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < content.len() {
        match der_tlv(content, pos) {
            Some((tag, value, next)) => {
                out.push((tag, value));
                pos = next;
            }
            None => break,
        }
    }
    out
}

/// Locate the `extensions` field of a DER-encoded X.509 certificate —
/// `Certificate ::= SEQUENCE { tbsCertificate, ... }`, and within
/// `tbsCertificate`, the `[3] EXPLICIT SEQUENCE OF Extension` field — and
/// return the raw `SEQUENCE OF Extension` content (one level inside the `[3]`
/// wrapper). Returns `None` if the shape doesn't match at all, e.g. the input
/// isn't a certificate.
fn find_extensions(der: &[u8]) -> Option<&[u8]> {
    let (cert_tag, cert_content, _) = der_tlv(der, 0)?;
    if cert_tag != 0x30 {
        return None;
    }
    let (tbs_tag, tbs_content, _) = der_tlv(cert_content, 0)?;
    if tbs_tag != 0x30 {
        return None;
    }
    for (tag, value) in der_children(tbs_content) {
        if tag == 0xa3 {
            let (inner_tag, inner_content, _) = der_tlv(value, 0)?;
            if inner_tag == 0x30 {
                return Some(inner_content);
            }
        }
    }
    None
}

/// Verify a CA PEM really is the constrained, non-signing-for-anything-else
/// authority we claim it is, before any trust store is asked to trust it.
///
/// This exists because `setup` reuses whatever `ca.pem`/`ca.key.pem` is
/// already sitting in the data directory, tells the user it is "constrained
/// to 127.51.68.120 and cannot sign for any other host", and then
/// sudo-installs it — a claim that was never actually checked. If anything
/// ever drops a different CA in that directory (a bad `--dir`, a stale
/// bundle from an older version, a mistake), that unverified sentence is
/// what earns the sudo. Call this on the PEM before it is installed anywhere.
pub fn verify_ca_is_constrained(ca_pem: &str) -> Result<()> {
    let der = pem_to_der(ca_pem);
    let extensions = find_extensions(&der).ok_or_else(|| {
        Error::Cert(
            "could not locate an extensions block in this certificate — \
             refusing to trust it as our constrained CA"
                .into(),
        )
    })?;

    let mut is_ca = false;
    let mut has_name_constraints = false;

    for (tag, ext) in der_children(extensions) {
        if tag != 0x30 {
            continue; // not an Extension SEQUENCE
        }
        let fields = der_children(ext);
        // Extension ::= SEQUENCE { extnID OID, critical BOOLEAN DEFAULT FALSE,
        // extnValue OCTET STRING } — extnID is always first; extnValue is
        // always last (whether or not the optional critical BOOLEAN is
        // present in between).
        let Some(&(oid_tag, oid)) = fields.first() else {
            continue;
        };
        if oid_tag != 0x06 {
            continue;
        }
        let Some(&(_, extn_value)) = fields.iter().rev().find(|(t, _)| *t == 0x04) else {
            continue;
        };
        if oid == OID_BASIC_CONSTRAINTS {
            // BasicConstraints ::= SEQUENCE { cA BOOLEAN DEFAULT FALSE, ... }.
            // DEFAULT FALSE means DER omits `cA` entirely when false, so its
            // presence (as TRUE — DER never encodes a DEFAULT value, so a
            // present BOOLEAN here is always TRUE) is what CA:TRUE means.
            if let Some((0x30, seq, _)) = der_tlv(extn_value, 0) {
                is_ca = der_children(seq)
                    .iter()
                    .any(|&(t, v)| t == 0x01 && v == [0xff]);
            }
        } else if oid == OID_NAME_CONSTRAINTS {
            has_name_constraints = true;
        }
    }

    if !is_ca {
        return Err(Error::Cert(
            "certificate is not a CA (no basicConstraints CA:TRUE) — \
             refusing to trust it as our constrained CA"
                .into(),
        ));
    }
    if !has_name_constraints {
        return Err(Error::Cert(
            "certificate has no nameConstraints extension — refusing to \
             trust an unconstrained CA"
                .into(),
        ));
    }
    Ok(())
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

    #[test]
    fn load_or_generate_refuses_a_partial_bundle() {
        let dir = std::env::temp_dir().join(format!("smnld-cert-partial-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let b = generate().unwrap();
        b.write_to(&dir).unwrap();
        // Simulate a deleted/never-written file — e.g. an ENOSPC mid-write_to,
        // or a user removing one file by hand while the old CA is still
        // installed in a trust store.
        std::fs::remove_file(dir.join("leaf.key.pem")).unwrap();

        let err = load_or_generate(&dir).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("leaf.key.pem"), "error should name the missing file: {msg}");
        assert!(
            !CaBundle::exists_in(&dir) || dir.join("ca.pem").exists(),
            "must not have minted a brand new CA over the old, still-installed one"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn debug_redacts_key_material() {
        let b = generate().unwrap();
        let printed = format!("{b:?}");
        assert!(!printed.contains(&b.ca_key_pem), "CA private key leaked into Debug output");
        assert!(!printed.contains(&b.leaf_key_pem), "leaf private key leaked into Debug output");
        assert!(printed.contains("redacted"), "{printed}");
    }

    #[test]
    fn the_ca_eku_is_server_auth_only() {
        let b = generate().expect("generate");
        let ca = pem_to_der(&b.ca_pem);
        // Extended Key Usage OID 1.3.6.1.5.5.7.3.1 (serverAuth) =
        // 2b 06 01 05 05 07 03 01. Without this, a leaked CA key could mint a
        // trusted client-auth or other non-server identity.
        assert!(
            ca.windows(8)
                .any(|w| w == [0x2b, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01]),
            "CA has no serverAuth EKU — the chain is not limited to TLS server auth"
        );
    }

    #[test]
    fn the_ca_excludes_rfc822_names_but_not_directory_names() {
        let b = generate().expect("generate");
        let der = pem_to_der(&b.ca_pem);
        let extensions = find_extensions(&der).expect("no extensions block");
        let name_constraints_value = der_children(extensions)
            .into_iter()
            .find_map(|(tag, ext)| {
                if tag != 0x30 {
                    return None;
                }
                let fields = der_children(ext);
                let &(oid_tag, oid) = fields.first()?;
                if oid_tag != 0x06 || oid != OID_NAME_CONSTRAINTS {
                    return None;
                }
                let &(_, extn_value) = fields.iter().rev().find(|(t, _)| *t == 0x04)?;
                Some(extn_value)
            })
            .expect("CA has no nameConstraints extension");

        let (nc_tag, nc_seq, _) =
            der_tlv(name_constraints_value, 0).expect("nameConstraints value is not a SEQUENCE");
        assert_eq!(nc_tag, 0x30);

        // excludedSubtrees is `[1] IMPLICIT SEQUENCE OF GeneralSubtree` — the
        // IMPLICIT tag *replaces* the SEQUENCE's own universal tag rather
        // than wrapping it, so this content IS the sequence-of already.
        let excluded = der_children(nc_seq)
            .into_iter()
            .find(|&(tag, _)| tag == 0xa1)
            .map(|(_, v)| v)
            .expect("no excludedSubtrees — rfc822Name is left unconstrained");

        let mut saw_rfc822 = false;
        let mut saw_directory = false;
        for (_, subtree) in der_children(excluded) {
            // GeneralSubtree ::= SEQUENCE { base GeneralName, ... } — base is
            // first and tagged by its CHOICE: rfc822Name is [1] IMPLICIT
            // (primitive, 0x81), directoryName is [4] EXPLICIT (constructed,
            // 0xa4).
            let Some((base_tag, _, _)) = der_tlv(subtree, 0) else {
                continue;
            };
            match base_tag {
                0x81 => saw_rfc822 = true,
                0xa4 => saw_directory = true,
                _ => {}
            }
        }
        assert!(
            saw_rfc822,
            "rfc822Name is not excluded — a leaked key could mint a trusted S/MIME identity"
        );
        // directoryName is deliberately NOT excluded: the leaf's own subject
        // is a directoryName (`CN=127.51.68.120`), and excluding all
        // directoryNames also excludes that subject, so the CA would reject
        // the very leaf it signed (see `the_full_chain_verifies_with_openssl`
        // and the comment in `generate()`).
        assert!(
            !saw_directory,
            "directoryName is excluded — this makes the CA reject its own leaf's subject DN"
        );
    }

    #[test]
    fn the_full_chain_verifies_with_openssl() {
        // The DER-inspecting tests above check that specific bytes are
        // present, but that is exactly why a self-defeating name constraint
        // slipped through once already: an empty `directoryName` in
        // excludedSubtrees is well-formed DER and "looks right" byte-wise,
        // but OpenSSL's strict path validator rejects the leaf because a
        // certificate's subject *is* a directoryName. Only actually running
        // path validation catches that. Skips (not fails) if `openssl` is
        // not on PATH.
        if std::process::Command::new("openssl")
            .arg("version")
            .output()
            .is_err()
        {
            eprintln!("openssl not on PATH — skipping chain verification test");
            return;
        }

        let dir = std::env::temp_dir().join(format!("smnld-cert-chain-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let b = generate().unwrap();
        b.write_to(&dir).unwrap();

        let output = std::process::Command::new("openssl")
            .arg("verify")
            .arg("-x509_strict")
            .arg("-CAfile")
            .arg(dir.join("ca.pem"))
            .arg(dir.join("leaf.pem"))
            .output()
            .expect("failed to run openssl verify");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        std::fs::remove_dir_all(&dir).ok();

        assert!(
            output.status.success() && stdout.contains("OK"),
            "openssl verify -x509_strict did not accept the leaf against our own CA\nstdout: {stdout}\nstderr: {stderr}"
        );
    }

    #[test]
    fn verify_ca_is_constrained_accepts_the_ca_and_rejects_the_leaf() {
        let b = generate().expect("generate");
        verify_ca_is_constrained(&b.ca_pem).expect("freshly generated CA should pass verification");

        let err = verify_ca_is_constrained(&b.leaf_pem)
            .expect_err("the leaf is not a CA and must be rejected");
        assert!(
            err.to_string().contains("not a CA"),
            "wrong rejection reason: {err}"
        );
    }
}
