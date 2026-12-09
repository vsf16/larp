//! Synthetic record fixtures only; no title files are required.
use larp_game::sgd5::{is_sgd5, records};

// A final, uncompressed raw DEFLATE block containing the ASCII bytes abc.
const PACKED: &[u8] = &[1, 3, 0, 0xfc, 0xff, b'a', b'b', b'c'];
const MARKER: [u8; 4] = 0x000D_DCE7u32.to_le_bytes();
const OFFSET: usize = 4 + 1 + 4 + 1 + 1 + 4;

fn fixture(packed: &[u8], unpacked_size: u32) -> Vec<u8> {
    let n = 12 + packed.len() as u32;
    let mut file = b"SGD5".to_vec();
    file.extend_from_slice(b"\x05test\0\x32");
    file.extend_from_slice(&n.to_le_bytes());
    file.extend_from_slice(&MARKER);
    file.extend_from_slice(&n.to_le_bytes());
    file.extend_from_slice(&unpacked_size.to_le_bytes());
    file.extend_from_slice(packed);
    file
}

#[test]
fn valid_record_round_trips() {
    let file = fixture(PACKED, 3);
    assert!(is_sgd5(&file));
    let found: Vec<_> = records(&file).collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].offset, OFFSET);
    assert_eq!(found[0].name, Some("test"));
    assert_eq!(found[0].kind, 0x32);
    assert_eq!(found[0].unpack().as_deref(), Some(&b"abc"[..]));
}

#[test]
fn rejects_inconsistent_record_lengths() {
    let mut file = fixture(PACKED, 3);
    file[OFFSET + 4..OFFSET + 8].copy_from_slice(&12u32.to_le_bytes());
    assert_eq!(records(&file).count(), 0);
}

#[test]
fn rejects_truncated_record_and_excessive_declared_output() {
    let mut file = fixture(PACKED, 3);
    file.pop();
    assert_eq!(records(&file).count(), 0);

    let file = fixture(PACKED, (64 << 20) + 1);
    assert_eq!(records(&file).count(), 0);
}

#[test]
fn rejects_invalid_deflate_and_wrong_unpacked_size() {
    // Reserved DEFLATE block type (BTYPE=3).
    let file = fixture(&[0x07], 3);
    assert!(records(&file).next().unwrap().unpack().is_none());

    for size in [2, 4] {
        let file = fixture(PACKED, size);
        assert!(records(&file).next().unwrap().unpack().is_none());
    }
}
