use super::*;
#[test]
fn generated_scalar_plist_values_parse_in_order() {
    let parsed: Result<Plist, _> = quick_xml::de::from_str(
        "<plist version=\"1.0\"><dict><key>name</key><string>app</string><key>enabled</key><true/></dict></plist>",
    );
    assert!(parsed.is_ok(), "{}", parsed.err().unwrap());
}
