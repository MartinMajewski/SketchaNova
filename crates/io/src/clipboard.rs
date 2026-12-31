//! The clipboard text of copied sketch geometry (research D13; contracts/project-file.md,
//! "Clipboard text").
use crate::FileError;
use crate::migrate::natural::geometry_to_4;
use crate::migrate::profiles::{largest_id, sketch_to_2};
use serde::{Deserialize, Serialize};
use sketchanova_sketch::{Geometry, Id, Ref};
use std::collections::BTreeSet;

/// The version of the clipboard text.
pub const GEOMETRY_VERSION: u32 = 6;
/// Version 4 adds the position of a dimension (spec 039). Version 3 needs no conversion.
const NO_POSITIONS: u64 = 3;

const KEY: &str = "sketchanova_geometry";
/// The key of the earlier application name. Paste continues to accept it.
const OLD_KEY: &str = "sketchcraft_geometry";

#[derive(Serialize, Deserialize)]
pub struct Clip {
    #[serde(alias = "sketchcraft_geometry")]
    sketchanova_geometry: u32,
    /// The key stays, so that a copy operates between versions (spec 023, R4).
    #[serde(rename = "sketch")]
    pub geometry: Geometry,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub implicit_circles: BTreeSet<Id>,
}

/// The text for the system clipboard. Projected parts never come along.
pub fn geometry_to_text(geometry: &Geometry) -> String {
    selection_to_text(geometry, BTreeSet::new())
}

/// Keep the circles that Copy added separate from the selected rows.
pub fn selection_to_text(geometry: &Geometry, implicit_circles: BTreeSet<Id>) -> String {
    let mut geometry = geometry.clone();
    geometry.projections.clear();
    geometry.elements.retain(|e| e.link.is_none());
    geometry.points.retain(|p| p.link.is_none());
    // A constraint cannot refer to a part that does not come along.
    let mut constraints = std::mem::take(&mut geometry.constraints);
    constraints.retain(|c| {
        c.refs.iter().all(|r| match r {
            Ref::Point(id) => geometry.point(*id).is_some(),
            Ref::Element(id) => geometry.element(*id).is_some(),
        })
    });
    geometry.constraints = constraints;
    serde_json::to_string(&Clip {
        sketchanova_geometry: GEOMETRY_VERSION,
        implicit_circles,
        geometry,
    })
    .unwrap_or_default()
}

/// `None`: the text is not SketchaNova geometry, so a paste does nothing.
pub fn geometry_from_text(text: &str) -> Option<Result<Geometry, FileError>> {
    Some(selection_from_text(text)?.map(|clip| clip.geometry))
}

/// Read the geometry and the selection for Paste.
pub fn selection_from_text(text: &str) -> Option<Result<Clip, FileError>> {
    let mut value: serde_json::Value = serde_json::from_str(text).ok()?;
    let version = match (value.get(KEY), value.get(OLD_KEY)) {
        (Some(_), Some(_)) => {
            return Some(Err(FileError::Damaged(
                "The copied geometry has two version keys.".into(),
            )));
        }
        (Some(v), None) | (None, Some(v)) => v,
        (None, None) => return None,
    };
    let version = version.as_u64();
    if matches!(version, Some(1..=5))
        && let Some(map) = value.as_object_mut()
    {
        map.remove("implicit_circles");
    }
    Some(match version {
        Some(from @ (1 | 2)) => upgrade(&mut value, from).and_then(|()| read(value)),
        Some(v) if (NO_POSITIONS..=u64::from(GEOMETRY_VERSION)).contains(&v) => read(value),
        Some(v) if v > u64::from(GEOMETRY_VERSION) => Err(FileError::Newer {
            file: u32::try_from(v).unwrap_or(u32::MAX),
            supported: GEOMETRY_VERSION,
        }),
        _ => Err(FileError::Damaged(
            "The copied geometry has a wrong version.".into(),
        )),
    })
}

fn read(value: serde_json::Value) -> Result<Clip, FileError> {
    let mut clip =
        serde_json::from_value::<Clip>(value).map_err(|e| FileError::Damaged(e.to_string()))?;
    // A paste must not make a project that does not open again.
    for c in &clip.geometry.constraints {
        if matches!(c.kind, sketchanova_sketch::ConstraintKind::Polygon { .. }) {
            sketchanova_sketch::check_refs(&c.kind, &c.refs, &clip.geometry)
                .map_err(|e| FileError::Damaged(e.to_string()))?;
        }
    }
    let mut list = clip.geometry.constraints.iter();
    if list.any(|c| !c.valid_options()) {
        return Err(FileError::Damaged(
            "The constraint cannot have this position or derived mark.".into(),
        ));
    }
    clip.implicit_circles.retain(|id| {
        clip.geometry.constraints.iter().any(|c| {
            c.refs.first() == Some(&Ref::Element(*id)) && clip.geometry.polygon_profile(c).is_some()
        })
    });
    Ok(clip)
}

/// Version 1 or 2 → 3, as the project file (spec 019, FR-038; spec 031, FR-016). The text has no id source, so the new
/// ids start above the largest one. A paste gives new ids in each case.
fn upgrade(value: &mut serde_json::Value, from: u64) -> Result<(), FileError> {
    let damaged = || FileError::Damaged("The copied geometry has no sketch.".into());
    let geometry = value.get_mut("sketch").ok_or_else(damaged)?;
    if from == 1 {
        let mut next = largest_id(geometry).saturating_add(1);
        sketch_to_2(geometry, &mut next, &BTreeSet::new()).map_err(FileError::Damaged)?;
    }
    geometry_to_4(geometry).map_err(FileError::Damaged)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::Project;

    fn outline() -> Geometry {
        let p = Project::sample("t");
        let v = p.pages[0].sketches();
        let s = &v
            .iter()
            .find(|v| v.sketch.name == "Outline")
            .unwrap()
            .sketch
            .geometry;
        let ids: Vec<_> = s.elements.iter().map(|e| e.id).collect();
        s.extract(&ids)
    }

    /// A constraint of the sample refers to projected geometry, which does not come along.
    #[test]
    fn constraints_without_their_geometry_do_not_come_along() {
        let mut p = Project::sample("t");
        let holes = p.pages[0].sketches()[1].sketch.geometry.clone();
        let copy = geometry_from_text(&geometry_to_text(&holes))
            .unwrap()
            .unwrap();
        assert!(!copy.constraints.is_empty());
        assert!(copy.constraints.len() < holes.constraints.len());
        let Project { pages, ids, .. } = &mut p;
        let target = pages[0].sketches()[0].sketch.id;
        let target = &mut pages[0].sketch_mut(target).unwrap().geometry;
        target.insert(ids, &copy).unwrap();
        p.validate().unwrap();
    }

    #[test]
    fn round_trip() {
        let s = outline();
        assert_eq!(geometry_from_text(&geometry_to_text(&s)), Some(Ok(s)));
    }

    /// A copy from the version before the profiles (spec 019, FR-038).
    #[test]
    fn version_1_text_with_a_fill_gives_a_natural_profile() {
        let text = r#"{"sketchanova_geometry":1,"sketch":{"points":[{"id":4,"pos":{"x":1.0,"y":2.0}}],
            "elements":[{"id":9,"name":"Disc","shape":{"Circle":{"center":4,"radius":3.0}},
            "style":{"stroke_mm":0.35,"stroke":[0,0,0,255],"fill":[1,2,3,4],"construction":false},
            "visible":true,"locked":false}],"constraints":[],"projections":[]}}"#;
        let copy = geometry_from_text(text).unwrap().unwrap();
        let mut target = Geometry::default();
        let mut ids = sketchanova_sketch::Ids::default();
        target.insert(&mut ids, &copy).unwrap();
        let kinds: Vec<_> = target
            .drawing()
            .iter()
            .map(|d| d.element.shape.kind())
            .collect();
        assert_eq!(kinds, ["Circle"]);
        assert_eq!(target.elements[0].fill, Some([1, 2, 3, 4]));
        let wrong = text.replace("\"id\":9", "\"id\":18446744073709551615");
        assert!(geometry_from_text(&wrong).unwrap().is_err());
    }

    /// Rule 8: without this check, the saved project does not open again.
    #[test]
    fn a_copied_arc_with_a_wrong_end_is_refused() {
        let point = |id: u64, x: f64, y: f64| format!(r#"{{"id":{id},"pos":{{"x":{x},"y":{y}}}}}"#);
        let points = [point(1, 0.0, 0.0), point(2, 10.0, 0.0), point(3, 0.0, 20.0)].join(",");
        let text = format!(
            r#"{{"sketchanova_geometry":2,"sketch":{{"points":[{points}],"elements":[{{"id":9,
            "name":"A","shape":{{"Arc":{{"center":1,"start":2,"end":3}}}},"style":{{"stroke_mm":0.35,
            "stroke":[0,0,0,255],"construction":false}},"visible":true,"locked":false}}],
            "constraints":[],"projections":[]}}}}"#
        );
        let copy = geometry_from_text(&text).unwrap().unwrap();
        let (mut target, mut ids) = (Geometry::default(), sketchanova_sketch::Ids::default());
        assert!(target.insert(&mut ids, &copy).is_err());
        assert_eq!(target, Geometry::default());
        // Version 1 text puts the end on the circle.
        let old = text.replace("geometry\":2", "geometry\":1");
        let copy = geometry_from_text(&old).unwrap().unwrap();
        target.insert(&mut ids, &copy).unwrap();
    }

    #[test]
    fn other_text_is_not_geometry() {
        assert_eq!(geometry_from_text("hello"), None);
        assert_eq!(geometry_from_text(r#"{"a":1}"#), None);
    }

    #[test]
    fn the_output_has_only_the_new_key() {
        let text = geometry_to_text(&outline());
        assert!(text.contains("\"sketchanova_geometry\":6"));
        assert!(!text.contains(OLD_KEY));
    }

    #[test]
    fn the_old_key_is_accepted() {
        let s = outline();
        let text = geometry_to_text(&s).replace(KEY, OLD_KEY);
        assert!(text.contains("\"sketchcraft_geometry\":6"));
        assert_eq!(geometry_from_text(&text), Some(Ok(s)));
    }

    #[test]
    fn the_two_keys_together_are_damaged() {
        for version in [1, 2] {
            let text = geometry_to_text(&outline()).replacen(
                '{',
                &format!("{{\"{OLD_KEY}\":{version},"),
                1,
            );
            assert!(matches!(
                geometry_from_text(&text),
                Some(Err(FileError::Damaged(_)))
            ));
        }
    }

    #[test]
    fn a_different_version_is_refused_for_each_key() {
        for key in [KEY, OLD_KEY] {
            let good = geometry_to_text(&outline()).replace(KEY, key);
            let from = format!("\"{key}\":6");
            let text = good.replace(&from, &format!("\"{key}\":7"));
            assert!(matches!(
                geometry_from_text(&text),
                Some(Err(FileError::Newer { file: 7, .. }))
            ));
            let text = good.replace(&from, &format!("\"{key}\":0"));
            assert!(matches!(
                geometry_from_text(&text),
                Some(Err(FileError::Damaged(_)))
            ));
        }
    }

    fn dimensions() -> Geometry {
        let file = include_str!("../tests/fixtures/format-5-sample.json");
        let project = crate::from_json(file).unwrap().project;
        project.pages[0].sketches()[0].sketch.geometry.clone()
    }

    /// Spec 039: a paste keeps the value and the position of each dimension.
    #[test]
    fn a_paste_keeps_dimensions() {
        let geometry = dimensions();
        let ids: Vec<_> = geometry.elements.iter().map(|e| e.id).collect();
        let text = geometry_to_text(&geometry.extract(&ids));
        let copy = geometry_from_text(&text).unwrap().unwrap();
        let (mut target, mut ids) = (Geometry::default(), sketchanova_sketch::Ids::default());
        target.insert(&mut ids, &copy).unwrap();
        let rows = |g: &Geometry| -> Vec<_> {
            let list = g.constraints.iter();
            list.map(|c| (c.kind.clone(), c.place)).collect()
        };
        assert_eq!(rows(&target), rows(&geometry));
        assert_eq!(rows(&target).len(), 5);
    }

    /// Version 3 has the data of version 4 without positions, so no older step runs on it.
    #[test]
    fn version_3_text_is_read_without_a_conversion() {
        let mut geometry = dimensions();
        geometry.constraints.iter_mut().for_each(|c| c.place = None);
        let text = geometry_to_text(&geometry).replace("geometry\":6", "geometry\":3");
        assert_eq!(geometry_from_text(&text), Some(Ok(geometry)));
    }

    #[test]
    fn version_4_keeps_positions_and_version_5_omits_pins_on_insert() {
        let g = dimensions();
        let old = geometry_to_text(&g).replace("geometry\":6", "geometry\":4");
        assert_eq!(geometry_from_text(&old), Some(Ok(g)));
        let file = include_str!("../tests/fixtures/format-6-sample.json");
        let project = crate::from_json(file).unwrap().project;
        let source = &project.pages[0].sketches()[0].sketch.geometry;
        let copy =
            geometry_from_text(&geometry_to_text(source).replace("geometry\":6", "geometry\":5"))
                .unwrap()
                .unwrap();
        assert_eq!(&copy, source);
        let mut target = Geometry::default();
        target
            .insert(&mut sketchanova_sketch::Ids::default(), &copy)
            .unwrap();
        assert_eq!(target.constraints.len() + 2, source.constraints.len());
        assert!(target.constraints[0].derived);
        target.sort_dimensions();
        assert!(!target.constraints[0].derived);
    }

    #[test]
    fn a_position_without_a_value_is_refused() {
        let mut geometry = outline();
        let mut list = geometry.constraints.iter_mut();
        let c = list.find(|c| !c.kind.is_dimension()).unwrap();
        c.place = Some([1., 1.]);
        assert!(matches!(
            geometry_from_text(&geometry_to_text(&geometry)),
            Some(Err(FileError::Damaged(_)))
        ));
    }

    /// Spec 031, FR-016: a copy from the version before the natural profiles.
    #[test]
    fn version_2_text_has_the_rules_of_the_project_file() {
        let text = include_str!("../tests/fixtures/clipboard-2.json");
        let copy = geometry_from_text(text).unwrap().unwrap();
        let file = crate::from_json(include_str!("../tests/fixtures/format-3-fills.json"));
        let project = file.unwrap().project;
        assert_eq!(copy, project.pages[0].sketches()[0].sketch.geometry);
        let (mut target, mut ids) = (Geometry::default(), sketchanova_sketch::Ids::default());
        target.insert(&mut ids, &copy).unwrap();
        assert_eq!(target.elements.len(), copy.elements.len());
    }
}
