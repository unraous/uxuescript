use super::*;
use serde_json::to_value;
use std::collections::HashMap;

#[test]
fn maps_known_characters_and_preserves_other_unicode() {
    let font_map = HashMap::from([('a', 'x'), ('b', 'y')]);
    assert_eq!(map("aéb", &font_map), "xéy");
}

#[test]
fn decrypts_questions_and_nested_material_with_the_same_font() {
    use crate::core::quiz::{
        Question,
        folio::{Passage, Section},
    };
    let questions: Vec<Question> =
        serde_json::from_str(include_str!("../../../assets/course-page/questions.json")).unwrap();
    let expected: Vec<Question> =
        serde_json::from_str(include_str!("../../../assets/course-page/decrypted.json")).unwrap();
    let raw = Folio {
        entries: vec![Entry::Section(Section {
            title: questions[0].data.stem.clone(),
            passage: Some(Passage {
                text: questions[0].data.stem.clone(),
                images: vec![],
            }),
            entries: questions.into_iter().map(Entry::Question).collect(),
        })],
        font: Some(include_bytes!("../../../assets/course-page/cxs-font.ttf").to_vec()),
        ..Default::default()
    };
    let decrypted = decrypt(raw);
    assert!(decrypted.font.is_none());
    let Entry::Section(section) = &decrypted.entries[0] else {
        panic!()
    };
    assert_eq!(section.title, expected[0].data.stem);
    assert_eq!(
        section.passage.as_ref().unwrap().text,
        expected[0].data.stem
    );
    let actual: Vec<_> = section
        .entries
        .iter()
        .map(|entry| match entry {
            Entry::Question(q) => q,
            _ => panic!(),
        })
        .collect();
    assert_eq!(to_value(actual).unwrap(), to_value(expected).unwrap());
    let unchanged = decrypt(decrypted.clone());
    let Entry::Section(unchanged_section) = &unchanged.entries[0] else {
        panic!()
    };
    assert_eq!(
        unchanged_section.passage.as_ref().unwrap().text,
        section.passage.as_ref().unwrap().text
    );
}
