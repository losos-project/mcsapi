use super::*;

fn block() -> [u8; 128] {
    let mut block = [0; 128];
    block[1..7].fill(255);
    // DEL, and serial number 7.
    block[8..10].copy_from_slice(&[0x10, 0xac]);
    block[12] = 7;
    block[72..90].copy_from_slice(b"\0\0\0\xfc\0DELL U2720Q\n ");
    block
}

#[test]
fn a_display_says_who_it_is() {
    let mut bytes = block();
    let identity = |bytes: &[u8]| Edid::new(bytes).unwrap().identity();
    let dell = DisplayIdentity::new("DEL".into(), "DELL U2720Q".into(), "7".into());
    assert_eq!(identity(&bytes), dell);
    bytes[90..108].copy_from_slice(b"\0\0\0\xff\0ABC123\n      ");
    assert_eq!(identity(&bytes).serial(), "ABC123");
}

#[test]
fn anything_else_is_no_edid() {
    assert!(Edid::new(&[]).is_none());
    assert!(Edid::new(&[0; 128]).is_none());
    assert!(Edid::new(&block()[..127]).is_none());
}
