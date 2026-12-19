// SPDX-License-Identifier: AGPL-3.0-or-later

//! The appearance settings of an event (ADR 0136): the project file and the consistency rules.

use freemapper_courseplan_model::{
    Appearance, AppearanceError, Blend, Event, ModelError, ScaleSizes, validate,
};

fn event(extra: &str) -> Event {
    let text = format!(
        r#"
format = 1

[event]
title = "T"

[sources]
map = "m.omap"

[[specials]]
kind = "start"
id = "S1"
map_mm = [0.0, 0.0]

[[specials]]
kind = "finish"
id = "F1"
map_mm = [50.0, 50.0]

[[controls]]
code = 31
map_mm = [10.0, 10.0]

[[courses]]
name = "A"
kind = "individual"
start = "S1"
finish = "F1"
controls = [{{ code = 31 }}]
{extra}"#
    );
    toml::from_str(&text).unwrap()
}

#[test]
fn an_event_without_appearance_has_none() {
    let e = event("");
    assert!(e.appearance.is_none());
    assert!(!toml::to_string(&e).unwrap().contains("appearance"));
}

#[test]
fn every_field_round_trips_through_the_project_file() {
    let e = event(
        r#"
[appearance]
circle_size_ratio = 1.5
line_width_ratio = 0.8
center_dot_mm = 0.4
number_size_ratio = 1.2
number_bold = true
number_font = "Arial"
number_outline_mm = 0.25
auto_leg_gap_mm = 3.5
scale_sizes = "relative_to_15000"
purple_cmyk = [0.1, 0.9, 0.2, 0.0]
descriptions_purple = false
ocad_overprint = true
blend = { kind = "layer", map_layer = 4 }
"#,
    );
    let a = e.appearance.as_ref().unwrap();
    assert_eq!(a.scale_sizes, Some(ScaleSizes::RelativeTo15000));
    assert_eq!(a.blend, Some(Blend::Layer { map_layer: 4 }));
    assert_eq!(a.purple_cmyk, Some([0.1, 0.9, 0.2, 0.0]));
    assert!(validate(&e).is_empty());
    let out = toml::to_string(&e).unwrap();
    assert_eq!(toml::from_str::<Event>(&out).unwrap(), e);
}

#[test]
fn a_missing_value_stays_missing() {
    let e = event("[appearance]\ncircle_size_ratio = 2.0\n");
    let out = toml::to_string(&e).unwrap();
    assert!(out.contains("circle_size_ratio"), "{out}");
    assert!(!out.contains("line_width_ratio"), "{out}");
    assert!(!out.contains("blend"), "{out}");
    assert_eq!(toml::from_str::<Event>(&out).unwrap(), e);
}

#[test]
fn the_scalings_and_blends_have_their_names() {
    for (word, scaling) in [
        ("none", ScaleSizes::None),
        ("relative_to_map", ScaleSizes::RelativeToMap),
        ("relative_to_15000", ScaleSizes::RelativeTo15000),
    ] {
        let e = event(&format!("[appearance]\nscale_sizes = \"{word}\"\n"));
        assert_eq!(e.appearance.unwrap().scale_sizes, Some(scaling));
        assert_eq!(scaling.as_str(), word);
        assert_eq!(ScaleSizes::parse(word), Some(scaling));
    }
    assert_eq!(ScaleSizes::parse("nope"), None);
    for word in ["off", "blend"] {
        let e = event(&format!("[appearance]\nblend = {{ kind = \"{word}\" }}\n"));
        assert!(e.appearance.unwrap().blend.is_some());
    }
}

fn refused(a: Appearance) -> AppearanceError {
    match a.check() {
        Err(e) => e,
        Ok(()) => panic!("{a:?} should be refused"),
    }
}

#[test]
fn values_at_the_edge_of_a_range_are_allowed() {
    for a in [
        Appearance {
            circle_size_ratio: Some(0.1),
            ..Default::default()
        },
        Appearance {
            line_width_ratio: Some(10.0),
            ..Default::default()
        },
        Appearance {
            number_size_ratio: Some(0.1),
            ..Default::default()
        },
        Appearance {
            center_dot_mm: Some(0.0),
            ..Default::default()
        },
        Appearance {
            number_outline_mm: Some(20.0),
            ..Default::default()
        },
        Appearance {
            auto_leg_gap_mm: Some(20.0),
            ..Default::default()
        },
        Appearance {
            purple_cmyk: Some([0.0, 1.0, 0.0, 1.0]),
            ..Default::default()
        },
        Appearance {
            number_font: Some("Roboto".into()),
            ..Default::default()
        },
    ] {
        assert_eq!(a.check(), Ok(()), "{a:?}");
    }
}

#[test]
fn a_ratio_outside_0_1_to_10_is_refused() {
    for v in [0.09, 10.01, -1.0, f64::NAN, f64::INFINITY] {
        let e = refused(Appearance {
            circle_size_ratio: Some(v),
            ..Default::default()
        });
        assert!(
            matches!(
                e,
                AppearanceError::Ratio {
                    field: "circle_size_ratio",
                    ..
                }
            ),
            "{e:?}"
        );
    }
    assert!(matches!(
        refused(Appearance {
            line_width_ratio: Some(0.0),
            ..Default::default()
        }),
        AppearanceError::Ratio {
            field: "line_width_ratio",
            ..
        }
    ));
    assert!(matches!(
        refused(Appearance {
            number_size_ratio: Some(11.0),
            ..Default::default()
        }),
        AppearanceError::Ratio {
            field: "number_size_ratio",
            ..
        }
    ));
}

#[test]
fn a_length_outside_0_to_20_mm_is_refused() {
    for (a, field) in [
        (
            Appearance {
                center_dot_mm: Some(-0.1),
                ..Default::default()
            },
            "center_dot_mm",
        ),
        (
            Appearance {
                number_outline_mm: Some(20.1),
                ..Default::default()
            },
            "number_outline_mm",
        ),
        (
            Appearance {
                auto_leg_gap_mm: Some(f64::NAN),
                ..Default::default()
            },
            "auto_leg_gap_mm",
        ),
    ] {
        assert!(matches!(refused(a), AppearanceError::Length { field: f, .. } if f == field));
    }
}

#[test]
fn a_cmyk_value_outside_0_to_1_is_refused() {
    for v in [
        [1.1, 0.0, 0.0, 0.0],
        [0.0, -0.1, 0.0, 0.0],
        [0.0, 0.0, f64::NAN, 0.0],
        [0.0, 0.0, 0.0, 2.0],
    ] {
        assert!(matches!(
            refused(Appearance {
                purple_cmyk: Some(v),
                ..Default::default()
            }),
            AppearanceError::Cmyk { .. }
        ));
    }
}

#[test]
fn only_roboto_and_arial_are_fonts() {
    for f in ["roboto", "Comic Sans", "", "Arial "] {
        assert!(matches!(
            refused(Appearance {
                number_font: Some(f.into()),
                ..Default::default()
            }),
            AppearanceError::Font { .. }
        ));
    }
}

#[test]
fn a_file_with_a_bad_value_is_found_by_validate() {
    let e = event("[appearance]\ncenter_dot_mm = 99.0\n");
    assert!(matches!(
        validate(&e).as_slice(),
        [ModelError::BadAppearance(AppearanceError::Length { .. })]
    ));
}

#[test]
fn drop_invalid_removes_only_the_bad_values() {
    let mut a = Appearance {
        circle_size_ratio: Some(50.0),
        line_width_ratio: Some(2.0),
        number_font: Some("Comic".into()),
        purple_cmyk: Some([0.0, 2.0, 0.0, 0.0]),
        number_bold: Some(true),
        ..Default::default()
    };
    assert_eq!(
        a.drop_invalid(),
        ["circle_size_ratio", "number_font", "purple_cmyk"]
    );
    assert_eq!(a.line_width_ratio, Some(2.0));
    assert_eq!(a.number_bold, Some(true));
    assert_eq!(a.check(), Ok(()));
}

#[test]
fn every_field_reads_and_writes_as_text() {
    use freemapper_courseplan_model::AppearanceField;
    let full = Appearance {
        circle_size_ratio: Some(1.5),
        line_width_ratio: Some(0.8),
        center_dot_mm: Some(0.4),
        number_size_ratio: Some(1.2),
        number_bold: Some(true),
        number_font: Some("Arial".into()),
        number_outline_mm: Some(0.25),
        auto_leg_gap_mm: Some(3.5),
        scale_sizes: Some(ScaleSizes::RelativeToMap),
        blend: Some(Blend::Layer { map_layer: 4 }),
        purple_cmyk: Some([0.1, 0.9, 0.2, 0.0]),
        descriptions_purple: Some(false),
        ocad_overprint: Some(true),
    };
    let mut back = Appearance::default();
    for field in AppearanceField::ALL {
        let text = full
            .text(field)
            .unwrap_or_else(|| panic!("{}", field.name()));
        assert!(back.set_text(field, Some(&text)), "{}", field.name());
    }
    assert_eq!(back, full);
    assert_eq!(
        full.text(AppearanceField::Blend).as_deref(),
        Some("layer:4")
    );
    assert_eq!(
        full.text(AppearanceField::PurpleCmyk).as_deref(),
        Some("0.1,0.9,0.2,0")
    );
    assert_eq!(AppearanceField::ALL.len(), 13);
    // a value that is no value of the field is refused and changes nothing
    assert!(!back.set_text(AppearanceField::CircleSizeRatio, Some("big")));
    assert!(!back.set_text(AppearanceField::Blend, Some("layer:x")));
    assert!(!back.set_text(AppearanceField::PurpleCmyk, Some("1,2,3")));
    assert_eq!(back, full);
    // no text clears
    for field in AppearanceField::ALL {
        assert!(back.set_text(field, None));
    }
    assert!(back.is_empty());
}

#[test]
fn a_map_layer_outside_0_to_1000_is_refused() {
    for layer in [0, 1, 1000] {
        let a = Appearance {
            blend: Some(Blend::Layer { map_layer: layer }),
            ..Default::default()
        };
        assert_eq!(a.check(), Ok(()), "{layer}");
    }
    for layer in [-1, 1001, i32::MAX, i32::MIN] {
        let a = Appearance {
            blend: Some(Blend::Layer { map_layer: layer }),
            ..Default::default()
        };
        assert_eq!(refused(a), AppearanceError::Layer { value: layer });
    }
}

#[test]
fn a_file_with_a_bad_map_layer_is_found_by_validate_and_dropped_alone() {
    let e = event("[appearance]\nblend = { kind = \"layer\", map_layer = 5000 }\n");
    assert!(matches!(
        validate(&e).as_slice(),
        [ModelError::BadAppearance(AppearanceError::Layer {
            value: 5000
        })]
    ));
    let mut a = Appearance {
        blend: Some(Blend::Layer { map_layer: -3 }),
        number_bold: Some(true),
        ..Default::default()
    };
    assert_eq!(a.drop_invalid(), ["blend"]);
    assert_eq!(a.blend, None);
    assert_eq!(a.number_bold, Some(true));
}
