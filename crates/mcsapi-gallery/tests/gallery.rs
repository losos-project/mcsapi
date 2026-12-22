use std::collections::HashSet;

use mcsapi_gallery::{Category, find, specimens};

#[test]
fn specimens_are_named_uniquely_and_grouped() {
    let mut names = HashSet::new();
    let mut last = Category::ALL[0];
    for specimen in specimens() {
        assert!(names.insert(specimen.name), "duplicate {}", specimen.name);
        assert!(!specimen.api.is_empty(), "{} lists no API", specimen.name);
        assert!(specimen.category >= last, "specimens are not grouped");
        last = specimen.category;
        assert_eq!(
            find(&specimen.name.to_uppercase()).unwrap().name,
            specimen.name
        );
    }
    assert!(find("no such widget").is_none());
}
