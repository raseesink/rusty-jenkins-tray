// Structural fixtures only; native smoke packages and executes the actual app.
pub fn thin() -> Vec<u8> {
    let mut bytes = Vec::new();
    for word in [0xfeedfacfu32, 0x0100000c, 0, 2, 2, 96, 0, 0, 0x19, 72] {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(b"__TEXT\0\0\0\0\0\0\0\0\0\0");
    for word in [0x1_0000_0000u64, 4096, 0, 129] {
        bytes.extend(word.to_le_bytes());
    }
    for word in [7u32, 5, 0, 0, 0x80000028, 24] {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(128u64.to_le_bytes());
    bytes.extend(0u64.to_le_bytes());
    bytes.push(0xc3);
    assert_eq!(bytes.len(), 129);
    bytes
}
pub fn fat(payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for word in [0xcafebabeu32, 1, 0x0100000c, 0, 28, payload.len() as u32, 0] {
        bytes.extend(word.to_be_bytes());
    }
    bytes.extend(payload);
    bytes
}
