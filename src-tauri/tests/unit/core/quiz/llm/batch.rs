use super::*;
use crate::core::quiz::folio::Passage;

fn archived() -> Folio {
    serde_json::from_str(include_str!("../../../../assets/course-page/folio.json")).unwrap()
}

#[test]
fn splits_reading_groups_without_losing_material_or_renumbering_questions() {
    let batches = prepare(archived(), 2).unwrap();
    assert_eq!(
        batches
            .iter()
            .map(|b| b.questions.len())
            .collect::<Vec<_>>(),
        [1, 2, 2, 1, 2, 2, 1, 1]
    );
    assert_eq!(batches[0].questions[0].question.data.blank_count, Some(10));
    let mut ids = Vec::new();
    for batch in &batches {
        for item in &batch.questions {
            ids.push(item.question.data.id.as_str());
        }
    }
    assert_eq!(
        ids,
        [
            "1", "2.1", "2.2", "2.3", "2.4", "2.5", "3.1", "3.2", "3.3", "3.4", "3.5", "4"
        ]
    );
    assert!(batches[0].materials.is_empty());
    assert_eq!(batches[1].questions[0].question.data.id, "2.1");
    assert_eq!(batches[2].questions[0].question.data.id, "2.3");
    assert_eq!(
        batches[1].materials[0].data.id,
        batches[2].materials[0].data.id
    );
    assert_eq!(
        batches[1].materials[0].data.text,
        batches[2].materials[0].data.text
    );
    assert_ne!(
        batches[1].materials[0].data.id,
        batches[4].materials[0].data.id
    );
    for batch in &batches[1..7] {
        assert_eq!(batch.materials.len(), 1);
        for item in &batch.questions {
            assert_eq!(item.passages, vec![batch.materials[0].data.id.clone()]);
        }
    }
}

#[test]
fn includes_outer_and_inner_material_once_per_batch() {
    // 人工给真实归档包一层材料，仅验证模型的递归能力；没有对应的真实页面样本。
    let mut folio = archived();
    folio.entries = vec![Entry::Section(Section {
        title: "共同要求".into(),
        passage: Some(Passage {
            text: "外层材料".into(),
            images: vec![],
        }),
        entries: folio.entries,
    })];
    let batches = prepare(folio, 5).unwrap();
    assert_eq!(batches[1].materials.len(), 2);
    assert_eq!(batches[1].materials[0].data.text, "外层材料");
    assert!(
        batches[1].materials[1]
            .data
            .text
            .contains("Why Urban Wildlife")
    );
    assert_eq!(batches[1].questions[0].passages.len(), 2);
}

#[test]
fn rejects_missing_blank_counts_and_duplicate_ids_before_requests() {
    for kind in ["填空题", "分录题"] {
        let mut folio = archived();
        let Entry::Section(section) = &mut folio.entries[0] else {
            panic!()
        };
        let Entry::Question(question) = &mut section.entries[0] else {
            panic!()
        };
        question.data.kind = kind.into();
        question.data.blank_count = None;
        assert!(
            prepare(folio, 5)
                .err()
                .unwrap()
                .to_string()
                .contains("空数")
        );
    }
    let mut folio = archived();
    folio.entries.push(folio.entries[0].clone());
    assert!(
        prepare(folio, 5)
            .err()
            .unwrap()
            .to_string()
            .contains("重复")
    );
}

#[test]
fn splits_image_heavy_questions_within_per_batch_image_cap() {
    let entries = (1..=5)
        .map(|id| {
            Entry::Question(Question {
                data: crate::core::quiz::QuestionData {
                    id: id.to_string(),
                    kind: "单选题".into(),
                    stem: "[图片1]".into(),
                    options: vec![
                        "A [图片2]".into(),
                        "B [图片3]".into(),
                        "C [图片4]".into(),
                        "D [图片5]".into(),
                    ],
                    blank_count: None,
                },
                images: (1..=5)
                    .map(|idx| QuestionImage {
                        marker: format!("图片{idx}"),
                        url: format!("https://p.cldisk.com/{id}-{idx}.png"),
                    })
                    .collect(),
            })
        })
        .collect();
    let batches = prepare(
        Folio {
            entries,
            ..Default::default()
        },
        5,
    )
    .unwrap();
    // 每题 5 张图片，单批上限 10 张，5 题拆成 2 + 2 + 1 批。
    assert_eq!(
        batches
            .iter()
            .map(|b| b.questions.len())
            .collect::<Vec<_>>(),
        vec![2, 2, 1]
    );
}

#[test]
fn keeps_zero_image_subquestions_grouped_even_when_passage_exceeds_image_cap() {
    let passage_images = (1..=11)
        .map(|idx| QuestionImage {
            marker: format!("图片{idx}"),
            url: format!("https://p.cldisk.com/p-{idx}.png"),
        })
        .collect();
    let child_entries = (1..=3)
        .map(|id| {
            Entry::Question(Question {
                data: crate::core::quiz::QuestionData {
                    id: format!("1.{id}"),
                    kind: "单选题".into(),
                    stem: format!("Sub {id}"),
                    options: vec!["A".into(), "B".into()],
                    blank_count: None,
                },
                images: vec![],
            })
        })
        .collect();
    let batches = prepare(
        Folio {
            entries: vec![Entry::Section(crate::core::quiz::folio::Section {
                title: "材料题".into(),
                passage: Some(crate::core::quiz::folio::Passage {
                    text: "共享材料".into(),
                    images: passage_images,
                }),
                entries: child_entries,
            })],
            ..Default::default()
        },
        5,
    )
    .unwrap();
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].questions.len(), 3);
}
