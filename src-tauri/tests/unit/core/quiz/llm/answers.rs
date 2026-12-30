use super::*;

#[test]
fn strict_answers_validate_ids_content_and_restore_order() {
    let questions: Vec<Question> = (1..=2)
        .map(|id| Question {
            data: crate::core::quiz::QuestionData {
                id: id.to_string(),
                kind: "单选题".into(),
                stem: "Choose A".into(),
                options: vec!["A".into()],
                blank_count: None,
            },
            images: Vec::new(),
        })
        .collect();
    let answers = parse(r#"{"answers":[{"index":"2","explanation":"","content":"B"},{"index":"1","explanation":"","content":"A"}]}"#, &questions).unwrap();
    assert_eq!(answers[0].index, "1");
    assert_eq!(answers[1].content, "B");
    for text in [
        r#"[{"index":"1","explanation":"unescaped "quote"","content":"A"}]"#,
        r#"[{"index":"1","explanation":"","content":"A"}]"#,
        r#"[{"index":"1","explanation":"","content":"A"},{"index":"1","explanation":"","content":"A"}]"#,
        r#"[{"index":"1","explanation":"","content":"A"},{"index":"3","explanation":"","content":"A"}]"#,
        r#"[{"index":"1","explanation":"","content":"A"},{"index":"2","explanation":"","content":" "}]"#,
    ] {
        assert!(parse(text, &questions).unwrap_err().is::<AnswerError>());
    }
}

#[test]
fn completion_requires_exactly_ten_nonempty_values() {
    let question = Question {
        data: crate::core::quiz::QuestionData {
            id: "1".into(),
            kind: "填空题".into(),
            stem: "十空段落匹配".into(),
            options: vec![],
            blank_count: Some(10),
        },
        images: vec![],
    };
    let output = |content: &str| {
        serde_json::json!([
            {"index":"1", "explanation":"", "content":content}
        ])
        .to_string()
    };
    let valid = "B;H;C;E;D;G;I;F;J;A";
    assert_eq!(
        parse(&output(valid), [&question]).unwrap()[0].content,
        valid
    );
    for content in [
        "B;H;C;E;D;G;I;F;J",
        "B;H;C;E;D;G;I;F;J;A;B",
        "B;H;C;E;D;G;I;F;J; ",
        "B；H；C；E；D；G；I；F；J；A",
    ] {
        assert!(
            parse(&output(content), [&question])
                .unwrap_err()
                .is::<AnswerError>()
        );
    }
}

#[test]
fn validates_choice_labels_and_unwraps_markdown_fences() {
    let single = Question {
        data: crate::core::quiz::QuestionData {
            id: "1".into(),
            kind: "单选题".into(),
            stem: "[图片1]".into(),
            options: vec!["A [图片2]".into(), "B [图片3]".into(), "C [图片4]".into()],
            blank_count: None,
        },
        images: vec![],
    };
    let fenced = "```json\n[{\"index\":\"1\",\"explanation\":\"ok\",\"content\":\"b.\"}]\n```";
    assert_eq!(parse(fenced, [&single]).unwrap()[0].content, "B");
    assert!(
        parse(
            r#"[{"index":"1","explanation":"ok","content":"D"}]"#,
            [&single]
        )
        .unwrap_err()
        .is::<AnswerError>()
    );

    let multi = Question {
        data: crate::core::quiz::QuestionData {
            id: "2".into(),
            kind: "多选题".into(),
            stem: "[图片1]".into(),
            options: vec!["A [图片2]".into(), "B [图片3]".into(), "C [图片4]".into()],
            blank_count: None,
        },
        images: vec![],
    };
    assert_eq!(
        parse(
            r#"[{"index":"2","explanation":"ok","content":"a, c, A"}]"#,
            [&multi]
        )
        .unwrap()[0]
            .content,
        "AC"
    );
    assert!(
        parse(
            r#"[{"index":"2","explanation":"ok","content":"AD"}]"#,
            [&multi]
        )
        .unwrap_err()
        .is::<AnswerError>()
    );
}

#[test]
fn repairs_unescaped_latex_backslashes_in_json_explanation() {
    let single = Question {
        data: crate::core::quiz::QuestionData {
            id: "1".into(),
            kind: "单选题".into(),
            stem: "[图片1]".into(),
            options: vec!["A [图片2]".into(), "B [图片3]".into()],
            blank_count: None,
        },
        images: vec![],
    };
    let raw = r#"[{"index":"1","explanation":"由 \lim_{x \to 0} \frac{\sin x}{x} = 1, \beta, \right 及 \underline{性质} 和 \u4e2d 推出 \"A\"","content":"A"}]"#;
    let parsed = parse(raw, [&single]).unwrap();
    assert_eq!(parsed[0].content, "A");
    assert!(parsed[0].explanation.contains(r"\lim"));
    assert!(parsed[0].explanation.contains(r"\frac"));
    assert!(parsed[0].explanation.contains(r"\beta"));
    assert!(parsed[0].explanation.contains(r"\right"));
    assert!(parsed[0].explanation.contains(r"\underline"));
    assert!(parsed[0].explanation.contains('中'));
}

#[test]
fn rejects_negated_prose_in_multichoice_and_handles_compact_fences_and_punctuated_labels() {
    let multi = Question {
        data: crate::core::quiz::QuestionData {
            id: "1".into(),
            kind: "多选题".into(),
            stem: "Choose".into(),
            options: vec!["A 1".into(), "B 2".into(), "C 3".into(), "D 4".into()],
            blank_count: None,
        },
        images: vec![],
    };
    for invalid in ["不选A，选BC", "排除D，选ABC", "bad"] {
        let content = serde_json::json!([
            {"index":"1", "explanation":"", "content":invalid}
        ])
        .to_string();
        assert!(
            parse(&content, [&multi]).unwrap_err().is::<AnswerError>(),
            "expected multi-choice rejection for {invalid}"
        );
    }

    let single_line_fence = "```[{\"index\":\"1\",\"explanation\":\"\",\"content\":\"AC\"}]```";
    assert_eq!(parse(single_line_fence, [&multi]).unwrap()[0].content, "AC");
    let no_tag_multiline = "```[\n{\"index\":\"1\",\"explanation\":\"\",\"content\":\"BD\"}\n]```";
    assert_eq!(parse(no_tag_multiline, [&multi]).unwrap()[0].content, "BD");

    let punctuated_matching = Question {
        data: crate::core::quiz::QuestionData {
            id: "2".into(),
            kind: "连线题".into(),
            stem: "Match".into(),
            options: vec!["第1组 (1) 苹果".into(), "第2组 A. apple".into()],
            blank_count: None,
        },
        images: vec![],
    };
    let parsed = parse(
        r#"[{"index":"2","explanation":"","content":"1:A"}]"#,
        [&punctuated_matching],
    )
    .unwrap();
    assert_eq!(parsed[0].content, "(1):A.");

    let short = Question {
        data: crate::core::quiz::QuestionData {
            id: "3".into(),
            kind: "简答题".into(),
            stem: "Compute".into(),
            options: vec![],
            blank_count: None,
        },
        images: vec![],
    };
    assert!(
        parse(
            r#"[{"index":"3","explanation":"","content":"\frac{1}{2}"}]"#,
            [&short]
        )
        .unwrap_err()
        .is::<AnswerError>()
    );
}

#[test]
fn validates_matching_pairs_and_rejects_invalid_prose_or_missing_items() {
    let matching = Question {
        data: crate::core::quiz::QuestionData {
            id: "8".into(),
            kind: "连线题".into(),
            stem: "Match".into(),
            options: vec![
                "第1组 1 苹果".into(),
                "第1组 2 书".into(),
                "第2组 A book".into(),
                "第2组 B apple".into(),
            ],
            blank_count: None,
        },
        images: vec![],
    };
    let output = |content: &str| {
        serde_json::json!([
            {"index":"8", "explanation":"", "content":content}
        ])
        .to_string()
    };

    assert_eq!(
        parse(&output("1：b；2：a；"), [&matching]).unwrap()[0].content,
        "1:B;2:A"
    );

    for invalid in [
        "无法确定（题目未提供连线选项）",
        "1:A",
        "1:A;1:B",
        "1:Z;2:A",
        "3:A;2:B",
        "1-A;2-B",
    ] {
        let mut err = parse(&output(invalid), [&matching]).unwrap_err();
        let answer_err = err.downcast_mut::<AnswerError>().unwrap();
        assert!(
            answer_err.choice_hint().is_some(),
            "expected hint for {invalid}"
        );
        assert!(answer_err.take_choice_fallback().is_none());
    }
}
