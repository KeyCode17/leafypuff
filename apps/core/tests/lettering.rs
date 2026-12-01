use leafypuff_core::domain::{
    LetteringItem, StyleRun, TextLettering, decode_letterings, encode_letterings,
};
use serde_json::{Map, Value, json};

fn run(start: u32, end: u32) -> StyleRun {
    StyleRun {
        start,
        end,
        font: "bungee".to_owned(),
        effect: "plain".to_owned(),
        color: 0xFF3A_434C,
        upper: true,
        extra: Map::new(),
    }
}

fn header(text: &str, runs: Vec<StyleRun>, scale: f64) -> TextLettering {
    TextLettering {
        key: "k1".to_owned(),
        text: text.to_owned(),
        runs,
        frame: "none".to_owned(),
        frame_color: 0xFFC2_459B,
        x: 0.2,
        y: 0.6,
        scale,
        rotation: 0.0,
        extra: Map::new(),
    }
}

#[test]
fn unknown_items_and_fields_round_trip() {
    let stored = json!([
        {
            "kind": "text",
            "key": "a",
            "text": "Friday",
            "runs": [{"start": 0, "end": 6, "font": "comet", "effect": "plain", "color": 1, "upper": false, "sparkle": true}],
            "frame": "none",
            "frame_color": 2,
            "x": 0.1,
            "y": 0.2,
            "scale": 1.0,
            "rotation": 0.0,
            "glow": 2
        },
        {"kind": "ink", "strokes": [1, 2, 3]}
    ]);

    let decoded = decode_letterings(&stored.to_string()).expect("the list decodes");

    assert_eq!(decoded.len(), 2);
    let LetteringItem::Text(text) = &decoded[0] else {
        panic!("the first item is a text header");
    };
    assert_eq!(text.extra.get("glow"), Some(&json!(2)));
    assert_eq!(text.runs[0].font, "comet");
    assert_eq!(text.runs[0].extra.get("sparkle"), Some(&json!(true)));
    assert!(matches!(decoded[1], LetteringItem::Foreign(_)));

    let encoded = encode_letterings(&decoded).expect("the list encodes");
    let again: Value = serde_json::from_str(&encoded).expect("the output is json");
    assert_eq!(again, stored);
}

#[test]
fn a_text_item_that_does_not_parse_is_kept_as_foreign() {
    let stored = json!([{"kind": "text", "text": 42}]);

    let decoded = decode_letterings(&stored.to_string()).expect("the list decodes");

    assert!(matches!(decoded[0], LetteringItem::Foreign(_)));
    let encoded: Value =
        serde_json::from_str(&encode_letterings(&decoded).expect("encodes")).expect("json");
    assert_eq!(encoded, stored);
}

#[test]
fn runs_must_cover_the_text() {
    assert!(
        header("Friday", vec![run(0, 3), run(4, 6)], 1.0)
            .validate()
            .is_err()
    );
    assert!(header("Friday", vec![run(0, 3)], 1.0).validate().is_err());
    assert!(
        header("Friday", vec![run(3, 6), run(0, 3)], 1.0)
            .validate()
            .is_err()
    );
    assert!(
        header("Friday", vec![run(0, 3), run(3, 6)], 1.0)
            .validate()
            .is_ok()
    );
}

#[test]
fn runs_count_chars_not_bytes() {
    assert!(header("héllo🙂", vec![run(0, 6)], 1.0).validate().is_ok());
    assert!(header("héllo🙂", vec![run(0, 9)], 1.0).validate().is_err());
}

#[test]
fn scale_out_of_bounds_is_invalid() {
    assert!(header("Friday", vec![run(0, 6)], 5.0).validate().is_err());
    assert!(header("Friday", vec![run(0, 6)], 0.1).validate().is_err());
}

#[test]
fn an_empty_header_has_no_runs() {
    assert!(header("", Vec::new(), 1.0).validate().is_ok());
}
