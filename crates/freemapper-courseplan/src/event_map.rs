// SPDX-License-Identifier: AGPL-3.0-or-later

//! Points an event at another map file of the same scale (ADR 0128).

use std::path::PathBuf;

use freemapper_courseplan_model::{Event, MapPoint};

use crate::edit::{EditError, apply};

/// What `set_event_map` needs to know of a map: its scale and the box around its objects.
#[derive(Debug, Clone, PartialEq)]
pub struct MapInfo {
    pub scale_denominator: u32,
    pub extent: Option<(MapPoint, MapPoint)>,
}

/// Makes `new_path` the map of the event. Refused, with nothing changed, when the scale of the new map
/// differs from the old one, or when a control or a point of a special object lies outside the new map.
/// The link to a `.ppen` file is not touched.
pub fn set_event_map(
    event: &mut Event,
    old: &MapInfo,
    new: &MapInfo,
    new_path: PathBuf,
) -> Result<(), EditError> {
    if old.scale_denominator != new.scale_denominator {
        return Err(EditError::MapScaleDiffers {
            old: old.scale_denominator,
            new: new.scale_denominator,
        });
    }
    if let Some((min, max)) = &new.extent {
        let inside = |p: &MapPoint| min.x <= p.x && p.x <= max.x && min.y <= p.y && p.y <= max.y;
        let controls = event
            .controls
            .iter()
            .map(|c| (c.code.0.as_str(), &c.map_mm));
        let specials = event
            .specials
            .iter()
            .flat_map(|s| s.points().into_iter().map(move |p| (s.id(), p)));
        if let Some((id, at)) = controls.chain(specials).find(|(_, p)| !inside(p)) {
            return Err(EditError::OutsideNewMap {
                id: id.to_owned(),
                at: at.clone(),
                min: min.clone(),
                max: max.clone(),
            });
        }
    }
    apply(event, |e| {
        e.sources.map = new_path;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use freemapper_courseplan_model::{Control, ControlCode, ControlDescription, ControlKind};

    use super::*;

    fn pt(x: f64, y: f64) -> MapPoint {
        MapPoint { x, y }
    }

    fn info(scale: u32, max: f64) -> MapInfo {
        MapInfo {
            scale_denominator: scale,
            extent: Some((pt(0.0, 0.0), pt(max, max))),
        }
    }

    fn event() -> Event {
        let mut e: Event = toml::from_str(
            "format = 1\n[event]\ntitle = \"t\"\n[sources]\nmap = \"old.omap\"\nppen = \"x.ppen\"\n",
        )
        .unwrap();
        e.controls = vec![Control {
            issue_at: Default::default(),
            punch: None,
            code: ControlCode("31".into()),
            kind: ControlKind::default(),
            map_mm: pt(50.0, 50.0),
            description: ControlDescription::default(),
            number: None,
            ppen_id: None,
            sheet: Default::default(),
        }];
        e
    }

    #[test]
    fn set_map_changes_the_path() {
        let mut e = event();
        set_event_map(
            &mut e,
            &info(10000, 100.0),
            &info(10000, 100.0),
            "new.omap".into(),
        )
        .unwrap();
        assert_eq!(e.sources.map, PathBuf::from("new.omap"));
    }

    #[test]
    fn set_map_refuses_other_scale() {
        let mut e = event();
        let before = e.clone();
        let err = set_event_map(
            &mut e,
            &info(10000, 100.0),
            &info(15000, 100.0),
            "n.omap".into(),
        )
        .unwrap_err();
        assert_eq!(
            err,
            EditError::MapScaleDiffers {
                old: 10000,
                new: 15000
            }
        );
        assert_eq!(e, before);
    }

    #[test]
    fn set_map_refuses_when_a_control_falls_outside() {
        let mut e = event();
        let before = e.clone();
        let err = set_event_map(
            &mut e,
            &info(10000, 100.0),
            &info(10000, 40.0),
            "n.omap".into(),
        )
        .unwrap_err();
        assert!(matches!(err, EditError::OutsideNewMap { ref id, .. } if id == "31"));
        assert_eq!(e, before);
    }

    #[test]
    fn set_map_keeps_ppen_link() {
        let mut e = event();
        set_event_map(
            &mut e,
            &info(10000, 100.0),
            &info(10000, 100.0),
            "n.omap".into(),
        )
        .unwrap();
        assert_eq!(e.sources.ppen, Some(PathBuf::from("x.ppen")));
    }
}
