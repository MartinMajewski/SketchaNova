//! L3: the project file, its format versions and migration steps, the clipboard text
//! (`specs/004-datamodel-and-file-operations/contracts/project-file.md`) and the SVG export
//! (`specs/016-svg-export/contracts/svg-file.md`).
mod clipboard;
mod migrate;
pub mod svg;

pub use clipboard::{
    Clip, GEOMETRY_VERSION, geometry_from_text, geometry_to_text, selection_from_text,
    selection_to_text,
};
pub use migrate::{FORMAT_VERSION, MIGRATIONS, Step, migrate};
use serde::Serialize;
use sketchanova_doc::Project;
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};

const APP: &str = "SketchaNova";
/// The earlier name of the application. Its files continue to open.
const OLD_APP: &str = "SketchCraft";
/// Files larger than this are refused before they are read (research D11).
pub const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub enum FileError {
    Io(String),
    TooLarge,
    NotSketchaNova,
    Damaged(String),
    Newer { file: u32, supported: u32 },
    Migration { from: u32, reason: String },
    Invalid(String),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::Io(e) => write!(f, "The file operation failed: {e}"),
            FileError::TooLarge => {
                f.write_str("The file is larger than 256 MiB. SketchaNova does not open it.")
            }
            FileError::NotSketchaNova => f.write_str("This file is not a SketchaNova project."),
            FileError::Damaged(e) => write!(f, "The file is damaged: {e}"),
            FileError::Newer { file, supported } => write!(
                f,
                "This file has format version {file}. This SketchaNova opens files up to version \
                 {supported}. Update SketchaNova to open this file."
            ),
            FileError::Migration { from, reason } => write!(
                f,
                "SketchaNova cannot change this file from format version {from}: {reason}"
            ),
            FileError::Invalid(e) => write!(f, "The file is not a correct project. {e}"),
        }
    }
}

impl std::error::Error for FileError {}

impl From<std::io::Error> for FileError {
    fn from(e: std::io::Error) -> Self {
        FileError::Io(e.to_string())
    }
}

/// A project that was read from a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    pub project: Project,
    /// The format version of the file, if it was older than [`FORMAT_VERSION`].
    pub upgraded_from: Option<u32>,
}

#[derive(Serialize)]
struct FileOut<'a> {
    format: u32,
    app: &'a str,
    project: &'a Project,
}

/// The file text of `project`, in the current format version.
pub fn to_json(project: &Project) -> Result<String, FileError> {
    serde_json::to_string_pretty(&FileOut {
        format: FORMAT_VERSION,
        app: APP,
        project,
    })
    .map_err(|e| FileError::Io(e.to_string()))
}

/// Reads file text. The text is hostile input: each step can refuse it.
pub fn from_json(text: &str) -> Result<Opened, FileError> {
    let mut value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| FileError::Damaged(e.to_string()))?;
    if !matches!(
        value.get("app").and_then(|a| a.as_str()),
        Some(APP | OLD_APP)
    ) {
        return Err(FileError::NotSketchaNova);
    }
    let format = value
        .get("format")
        .and_then(|f| f.as_u64())
        .filter(|&f| f >= 1)
        // A number that is too large is also a newer version.
        .map(|f| u32::try_from(f).unwrap_or(u32::MAX))
        .ok_or_else(|| FileError::Damaged("The format version is missing.".into()))?;
    let unknown = value.as_object().and_then(|parts| {
        let known = ["format", "app", "project"];
        parts.keys().find(|k| !known.contains(&k.as_str())).cloned()
    });
    if format > FORMAT_VERSION {
        return Err(FileError::Newer {
            file: format,
            supported: FORMAT_VERSION,
        });
    }
    // After the version check: a newer version can have more parts.
    if let Some(name) = unknown {
        return Err(FileError::Damaged(format!(
            "The part \"{name}\" is unknown."
        )));
    }
    migrate(&mut value, format, MIGRATIONS)?;
    let project: Project = serde_json::from_value(value["project"].take())
        .map_err(|e| FileError::Damaged(e.to_string()))?;
    project.validate().map_err(FileError::Invalid)?;
    Ok(Opened {
        project,
        upgraded_from: (format < FORMAT_VERSION).then_some(format),
    })
}

/// Opens a project file. Refuses files larger than [`MAX_FILE_BYTES`] before it reads them.
pub fn open(path: &Path) -> Result<Opened, FileError> {
    if std::fs::metadata(path)?.len() > MAX_FILE_BYTES {
        return Err(FileError::TooLarge);
    }
    from_json(&std::fs::read_to_string(path)?)
}

pub fn save(path: &Path, project: &Project) -> Result<(), FileError> {
    // Never replace a good file with one that does not open again.
    project.validate().map_err(FileError::Invalid)?;
    write_atomic(path, &to_json(project)?)
}

/// Writes a temporary file in the same folder, then renames it over `path`.
/// If a step fails, the old file stays as it was (research D10, FR-046).
fn write_atomic(path: &Path, text: &str) -> Result<(), FileError> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let write = || -> std::io::Result<()> {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        std::fs::rename(&tmp, path)
    };
    write().map_err(|e| {
        // The temporary file can be missing; that is not a second error.
        let _ = std::fs::remove_file(&tmp);
        FileError::from(e)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn all_sample_formats_keep_their_points_and_shapes_on_open() {
        use serde_json::Value;
        use std::collections::BTreeMap;
        fn collect(v: &Value, out: &mut BTreeMap<u64, Value>) {
            match v {
                Value::Array(items) => {
                    for item in items {
                        collect(item, out)
                    }
                }
                Value::Object(map) => {
                    if let Some(id) = v["id"].as_u64()
                        && let Some(data) = map.get("pos").or_else(|| map.get("shape"))
                    {
                        let value = if map.contains_key("pos") {
                            serde_json::to_value(
                                serde_json::from_value::<sketchanova_geom::Point>(data.clone())
                                    .unwrap(),
                            )
                            .unwrap()
                        } else {
                            data.clone()
                        };
                        assert!(out.insert(id, value).is_none());
                    }
                    for item in map.values() {
                        collect(item, out)
                    }
                }
                _ => {}
            }
        }
        let sample = to_json(&Project::sample("Plate")).unwrap();
        let show = to_json(&Project::showcase("Showcase")).unwrap();
        for text in [
            &sample,
            &show,
            include_str!("../../../assets/samples/Flange 01.sketchanova"),
            include_str!("../../../assets/samples/Application mark.sketchanova"),
            include_str!("../tests/fixtures/Flange 01.sketchcraft"),
            include_str!("../tests/fixtures/format-1-fills.json"),
            include_str!("../tests/fixtures/format-3-fills.json"),
            include_str!("../tests/fixtures/format-1-sample.json"),
            include_str!("../tests/fixtures/format-2-sample.json"),
            include_str!("../tests/fixtures/format-3-sample.json"),
            include_str!("../tests/fixtures/format-4-sample.json"),
            include_str!("../tests/fixtures/format-5-sample.json"),
            include_str!("../tests/fixtures/format-6-sample.json"),
        ] {
            let mut before = BTreeMap::new();
            let mut raw: Value = serde_json::from_str(text).unwrap();
            // The old fill fixtures need new arc ends and a conversion of profiles.
            let format = raw["format"].as_u64().unwrap() as u32;
            let mut original = BTreeMap::new();
            collect(&raw, &mut original);
            if format < 4 {
                crate::migrate(&mut raw, format, crate::MIGRATIONS).unwrap();
            }
            collect(&raw, &mut before);
            let opened = from_json(text).unwrap().project;
            let mut after = BTreeMap::new();
            collect(&serde_json::to_value(&opened).unwrap(), &mut after);
            assert!(!before.is_empty());
            assert_eq!(before, after, "{}", opened.name);
            for (id, value) in original {
                if value.get("x").is_some() || value.get("Circle").is_some() {
                    assert_eq!(after.get(&id), Some(&value));
                }
            }
        }
    }

    #[test]
    fn old_equal_and_tangent_rules_act_only_if_satisfied() {
        use sketchanova_sketch::{ConstraintKind as K, ConstraintState as State};
        let text = include_str!("../tests/fixtures/format-1-sample.json");
        let project = from_json(text).unwrap().project;
        let mut seen = [false; 2];
        for page in &project.pages {
            for view in page.sketches() {
                let g = &view.sketch.geometry;
                for c in &g.constraints {
                    let i = match c.kind {
                        K::Equal => 0,
                        K::Tangent => 1,
                        _ => continue,
                    };
                    assert_ne!(g.constraint_state(c), State::NoEffect);
                    seen[i] |= g.constraint_state(c) == State::Satisfied;
                }
            }
        }
        assert_eq!(seen, [true, true]);
        let changed = text.replacen(r#""radius": 4.0"#, r#""radius": 4.5"#, 1);
        let opened = from_json(&changed).unwrap().project;
        let g = &opened.pages[0].sketches()[1].sketch.geometry;
        assert!(
            g.constraints
                .iter()
                .any(|c| c.kind == K::Equal && g.constraint_state(c) == State::NotSatisfied)
        );
        assert!(g.elements.iter().any(|e| matches!(
            e.shape,
            sketchanova_sketch::Shape::Circle { radius: 4.5, .. }
        )));
    }

    #[test]
    fn new_line_survives_a_format_one_save() {
        let mut project = Project::sample("Mounting plate");
        let target = project.pages[0].sketches()[1].sketch.id;
        project.pages[0]
            .sketch_mut(target)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                Point::new(-1.25, 2.0),
                Point::new(5.0, -6.75),
            )
            .unwrap();
        let path = dir("line").join("line.sketchanova");
        save(&path, &project).unwrap();
        assert_eq!(FORMAT_VERSION, 7);
        let reopened = open(&path).unwrap();
        assert_eq!(reopened.upgraded_from, None);
        assert_eq!(reopened.project, project);
        assert_eq!(reopened.project.ids, project.ids);
    }

    use super::*;
    use sketchanova_geom::Point;
    use sketchanova_sketch::{Geometry, Shape};
    use std::time::Instant;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sketchanova-io-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn save_then_open_is_equal() {
        let d = dir("roundtrip");
        for p in [
            Project::sample("Mounting plate"),
            Project::showcase("Structure sample"),
            from_json(include_str!(
                "../../../assets/samples/Flange 01.sketchanova"
            ))
            .unwrap()
            .project,
        ] {
            let path = d.join("p.sketchanova");
            save(&path, &p).unwrap();
            let o = open(&path).unwrap();
            assert_eq!(o.project, p);
            assert_eq!(o.upgraded_from, None);
        }
    }

    #[test]
    fn save_and_open_preserve_nested_groups_with_a_projection() {
        let mut project = Project::new("Nested");
        let page = &mut project.pages[0];
        let source = page.sketches()[0].sketch.id;
        let line = page
            .sketch_mut(source)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                Point::new(0.0, 0.0),
                Point::new(10.0, 0.0),
            )
            .unwrap();
        let target = sketchanova_doc::Sketch::new(&mut project.ids, "Target");
        let target_id = target.id;
        page.layers.push(sketchanova_doc::TreeNode::Sketch(target));
        page.project(
            &mut project.ids,
            target_id,
            source,
            sketchanova_sketch::Ref::Element(line),
        )
        .unwrap();
        page.group_sketches(&[source, target_id], &mut project.ids)
            .unwrap();
        page.group_sketches(&[target_id, source], &mut project.ids)
            .unwrap();

        let directory = dir("nested-groups");
        let path = directory.join("project.sketchanova");
        save(&path, &project).unwrap();
        let reopened = open(&path).unwrap();
        assert_eq!(reopened.project, project);
        assert_eq!(reopened.upgraded_from, None);
        reopened.project.validate().unwrap();
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn save_and_open_preserve_moved_groups_sketches_and_reordered_elements() {
        let mut project = Project::new("Reordered");
        let page = &mut project.pages[0];
        let source_id = page.sketches()[0].sketch.id;
        let line_a = page
            .sketch_mut(source_id)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                Point::new(0.0, 0.0),
                Point::new(10.0, 0.0),
            )
            .unwrap();
        let line_b = page
            .sketch_mut(source_id)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                Point::new(0.0, 5.0),
                Point::new(10.0, 5.0),
            )
            .unwrap();
        let line_c = page
            .sketch_mut(source_id)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                Point::new(0.0, 10.0),
                Point::new(10.0, 10.0),
            )
            .unwrap();

        let target = sketchanova_doc::Sketch::new(&mut project.ids, "Target");
        let target_id = target.id;
        let sibling = sketchanova_doc::Sketch::new(&mut project.ids, "Sibling");
        let sibling_id = sibling.id;
        let group_a = project.ids.fresh();
        let group_b = project.ids.fresh();
        let nested_group = project.ids.fresh();
        page.layers.extend([
            sketchanova_doc::TreeNode::Group(sketchanova_doc::Group {
                id: group_a,
                name: "Group A".into(),
                visible: true,
                locked: false,
                children: vec![sketchanova_doc::TreeNode::Group(sketchanova_doc::Group {
                    id: nested_group,
                    name: "Nested".into(),
                    visible: true,
                    locked: false,
                    children: vec![sketchanova_doc::TreeNode::Sketch(target)],
                })],
            }),
            sketchanova_doc::TreeNode::Group(sketchanova_doc::Group {
                id: group_b,
                name: "Group B".into(),
                visible: true,
                locked: false,
                children: vec![sketchanova_doc::TreeNode::Sketch(sibling)],
            }),
        ]);

        // Add a cross-sketch projection and listed geometry to Target, then reorder elements.
        let target_line_1 = page
            .sketch_mut(target_id)
            .unwrap()
            .geometry
            .add_line(&mut project.ids, Point::new(1.0, 1.0), Point::new(4.0, 1.0))
            .unwrap();
        page.project(
            &mut project.ids,
            target_id,
            source_id,
            sketchanova_sketch::Ref::Element(line_a),
        )
        .unwrap();
        let target_line_2 = page
            .sketch_mut(target_id)
            .unwrap()
            .geometry
            .add_line(&mut project.ids, Point::new(1.0, 2.0), Point::new(4.0, 2.0))
            .unwrap();

        assert_eq!(
            page.sketch_mut(source_id)
                .unwrap()
                .geometry
                .reorder_element(line_a, 3),
            Ok(true)
        );
        assert_eq!(
            page.sketch_mut(target_id)
                .unwrap()
                .geometry
                .reorder_element(target_line_1, 2),
            Ok(true)
        );

        // Move the nested group into Group B and move the source sketch into Nested.
        assert_eq!(page.move_node(nested_group, Some(group_b), 0), Ok(true));
        assert_eq!(page.move_node(source_id, Some(nested_group), 1), Ok(true));
        assert_eq!(page.move_node(sibling_id, None, 0), Ok(true));
        page.refresh_projections();
        project.validate().unwrap();

        let directory = dir("reordered-tree");
        let path = directory.join("project.sketchanova");
        save(&path, &project).unwrap();
        assert_eq!(FORMAT_VERSION, 7);
        let mut reopened = open(&path).unwrap();
        assert_eq!(reopened.upgraded_from, None);
        assert_eq!(reopened.project, project);
        reopened.project.validate().unwrap();

        let reopened_page = &mut reopened.project.pages[0];
        reopened_page.refresh_projections();
        let source_elements: Vec<_> = reopened_page
            .sketch(source_id)
            .unwrap()
            .geometry
            .elements
            .iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(source_elements, vec![line_b, line_c, line_a]);
        let target_listed: Vec<_> = reopened_page
            .sketch(target_id)
            .unwrap()
            .geometry
            .elements
            .iter()
            .filter(|e| e.link.is_none())
            .map(|e| e.id)
            .collect();
        assert_eq!(target_listed, vec![target_line_2, target_line_1]);
        assert!(
            reopened_page
                .sketch(target_id)
                .unwrap()
                .geometry
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn ten_thousand_elements_in_less_than_one_second() {
        let mut p = Project::new("big");
        let sketch = p.pages[0].sketches()[0].sketch.id;
        let s = &mut p.pages[0].sketch_mut(sketch).unwrap().geometry;
        for i in 0..10_000 {
            let y = f64::from(i) * 0.01;
            let a = s.add_point(&mut p.ids, Point::new(0.0, y)).unwrap();
            let b = s.add_point(&mut p.ids, Point::new(10.0, y)).unwrap();
            s.add_element(&mut p.ids, "l", Shape::Line { a, b })
                .unwrap();
        }
        let path = dir("big").join("big.sketchanova");
        let t = Instant::now();
        save(&path, &p).unwrap();
        let o = open(&path).unwrap();
        let took = t.elapsed();
        assert_eq!(o.project, p);
        // Debug builds are slower; SC-005 is for the release build.
        if !cfg!(debug_assertions) {
            assert!(took.as_secs_f64() < 1.0, "{took:?}");
        }
    }

    fn geometry<'a>(p: &'a Project, sketch: &str) -> &'a Geometry {
        let sketches = p.pages[0].sketches();
        let found = sketches.iter().find(|v| v.sketch.name == sketch).unwrap();
        &found.sketch.geometry
    }

    /// Spec 019, FR-035 and spec 031, FR-016: closed shapes keep their fill and all states, and
    /// each arc end is on its circle.
    #[test]
    fn format_1_fills_stay_on_their_shapes() {
        let text = include_str!("../tests/fixtures/format-1-fills.json");
        let opened = from_json(text).unwrap();
        assert_eq!(opened.upgraded_from, Some(1));
        let p = opened.project;
        let a = geometry(&p, "A");
        let order: Vec<_> = a
            .drawing()
            .iter()
            .map(|d| {
                (
                    d.element.shape.kind(),
                    d.element.name.clone(),
                    d.visible,
                    d.locked,
                )
            })
            .collect();
        let row = |kind, name: &str, state: bool| (kind, name.to_owned(), state, !state);
        assert_eq!(
            order[..4],
            [
                row("Line", "Back", true),
                row("Circle", "Disc", true),
                row("Line", "Front", true),
                row("Polygon", "Badge", false),
            ]
        );
        for name in ["Disc", "Badge"] {
            let e = a.elements.iter().find(|e| e.name == name).unwrap();
            assert!(e.is_natural() && e.fill.is_some(), "{name}");
        }
        // The projected copy has no fill, and the projection of the old arc end does not move.
        let b = geometry(&p, "B");
        assert!(b.elements.iter().all(|e| !e.is_composed()));
        let at = |s: &Geometry, id: u64| s.point(sketchanova_sketch::Id(id)).unwrap().pos;
        assert_eq!((at(a, 18).y, at(b, 51).y), (70.0, 70.0));
        assert_eq!(at(a, 21).y, 140.0, "the neighbour keeps its end");
        for name in ["Free arc", "Used arc"] {
            let arc = a.elements.iter().find(|e| e.name == name).unwrap();
            assert!(a.end_error(&arc.shape) < 1e-9);
        }
        // The new file opens without a change.
        let again = from_json(&to_json(&p).unwrap()).unwrap();
        assert_eq!((again.upgraded_from, again.project), (None, p));
    }

    /// The first files of format 2 must open in all later versions.
    #[test]
    fn format_2_fixture_opens() {
        let text = include_str!("../tests/fixtures/format-2-sample.json");
        let opened = from_json(text).unwrap();
        assert_eq!(opened.upgraded_from, (FORMAT_VERSION > 2).then_some(2));
        let s = geometry(&opened.project, "Layer 1");
        let profile = |name: &str| s.elements.iter().find(|e| e.name == name).unwrap();
        let (plate, flap, open) = (profile("Plate"), profile("Flap"), profile("Open"));
        assert_eq!(
            s.rings(plate, 96).unwrap().len(),
            2,
            "an outline and a hole"
        );
        assert!(s.rings(flap, 96).is_some() && s.rings(open, 96).is_none());
        let shared = plate
            .members()
            .iter()
            .filter(|m| flap.members().contains(m));
        assert_eq!(shared.count(), 1);
    }

    /// The first files of format 3 must open in all later versions.
    #[test]
    fn format_3_fixture_opens() {
        let text = include_str!("../tests/fixtures/format-3-sample.json");
        let opened = from_json(text).unwrap();
        assert_eq!(opened.upgraded_from, (FORMAT_VERSION > 3).then_some(3));
        let old = from_json(include_str!("../tests/fixtures/format-2-sample.json")).unwrap();
        assert_eq!(opened.project, old.project);
    }

    /// Spec 023, SC-002: the names of format 2 in the new file give the old file again.
    #[test]
    fn the_step_to_format_3_changes_only_three_names() {
        fn old_names(v: &mut serde_json::Value) {
            use serde_json::Value;
            match v {
                Value::Array(items) => items.iter_mut().for_each(old_names),
                Value::Object(fields) => {
                    for (new, old) in [
                        ("Sketch", "Layer"),
                        ("geometry", "sketch"),
                        ("source_sketch", "source_layer"),
                    ] {
                        if let Some(value) = fields.remove(new) {
                            fields.insert(old.into(), value);
                        }
                    }
                    fields.values_mut().for_each(old_names);
                }
                _ => {}
            }
        }
        // A user can give a sketch each name.
        let user = include_str!("../tests/fixtures/format-2-sample.json")
            .replace("\"Layer 1\"", "\"source_layer\"");
        let with_projection = include_str!("../tests/fixtures/format-1-sample.json");
        let mut with_projection: serde_json::Value = serde_json::from_str(with_projection).unwrap();
        migrate(&mut with_projection, 1, &MIGRATIONS[..1]).unwrap();
        assert!(with_projection.to_string().contains("source_layer"));
        // Groups in groups, and a projection without a source.
        let mut nested = with_projection.clone();
        let layers = nested.pointer_mut("/project/pages/0/layers").unwrap();
        for node in layers.as_array_mut().unwrap().iter_mut() {
            let list = node.pointer_mut("/Layer/sketch/projections").unwrap();
            for projection in list.as_array_mut().unwrap() {
                projection["lost"] = serde_json::json!(true);
            }
        }
        for id in [9001, 9002] {
            *layers = serde_json::json!([{ "Group": {
                "id": id, "name": "Layer", "visible": false, "locked": true,
                "children": layers.take(),
            } }]);
        }
        for old in [
            serde_json::from_str(&user).unwrap(),
            with_projection,
            nested,
        ] {
            let mut new: serde_json::Value = old.clone();
            migrate(&mut new, 2, &MIGRATIONS[..2]).unwrap();
            assert_ne!(new, old);
            assert!(!new.to_string().contains("\"Layer\":"));
            old_names(&mut new);
            assert_eq!(new, old);
        }
    }

    /// Each accepted project opens again, also with the most groups and the deepest content.
    #[test]
    fn a_project_with_too_many_nested_groups_is_refused() {
        use sketchanova_doc::{Group, MAX_GROUP_DEPTH, TreeNode};
        let mut project = Project::sample("Deep");
        let Project { pages, ids, .. } = &mut project;
        let page = &mut pages[0];
        let outline = page.sketches()[0].sketch.id;
        let edge = page.sketch(outline).unwrap().geometry.elements[0].id;
        let id = page.create_profile(ids, outline, &[edge]).unwrap();
        let geometry = &mut page.sketch_mut(outline).unwrap().geometry;
        geometry.element_mut(id).unwrap().fill = Some([1, 2, 3, 4]);
        let wrap = |project: &mut Project| {
            let id = project.ids.fresh();
            let children = std::mem::take(&mut project.pages[0].layers);
            project.pages[0].layers = vec![TreeNode::Group(Group {
                id,
                name: "Group".into(),
                visible: true,
                locked: false,
                children,
            })];
        };
        for _ in 0..MAX_GROUP_DEPTH {
            wrap(&mut project);
        }
        project.validate().unwrap();
        assert_eq!(
            from_json(&to_json(&project).unwrap()).unwrap().project,
            project
        );
        wrap(&mut project);
        let path = dir("deep").join("deep.sketchanova");
        assert!(matches!(save(&path, &project), Err(FileError::Invalid(_))));
        assert!(!path.exists());
    }

    /// The next save would remove an unknown part.
    #[test]
    fn unknown_parts_of_a_file_are_refused() {
        let good: serde_json::Value =
            serde_json::from_str(&to_json(&Project::sample("t")).unwrap()).unwrap();
        let element = "/project/pages/0/layers/0/Sketch/geometry/elements/0";
        for path in [
            "".to_owned(),
            "/project".to_owned(),
            "/project/ids".to_owned(),
            "/project/pages/0".to_owned(),
            "/project/pages/0/layers/0/Sketch".to_owned(),
            "/project/pages/0/layers/0/Sketch/geometry".to_owned(),
            "/project/pages/0/layers/0/Sketch/geometry/points/0".to_owned(),
            "/project/pages/0/layers/0/Sketch/geometry/points/0/pos".to_owned(),
            "/project/pages/0/layers/0/Sketch/geometry/constraints/0".to_owned(),
            element.to_owned(),
            format!("{element}/style"),
            format!("{element}/shape/Line"),
        ] {
            let mut bad = good.clone();
            // An element can have a fill, but its style and its shape cannot.
            let key = if path == element { "area" } else { "fill" };
            bad.pointer_mut(&path).unwrap()[key] = serde_json::json!(null);
            assert!(from_json(&bad.to_string()).is_err(), "{path}");
        }
        // A profile came with format 2.
        let old = include_str!("../tests/fixtures/format-2-sample.json");
        let old = old.replacen("\"format\": 2", "\"format\": 1", 1);
        let error = from_json(&old).unwrap_err().to_string();
        assert!(error.contains("profile"), "{error}");
        // A very large version number is a newer version.
        let newer = r#"{"format":4294967296,"app":"SketchaNova","project":{}}"#;
        assert!(matches!(from_json(newer), Err(FileError::Newer { .. })));
    }

    /// Mixed names and damaged parts give a reason.
    #[test]
    fn hostile_format_2_files_are_refused() {
        let text = include_str!("../tests/fixtures/format-2-sample.json");
        let good: serde_json::Value = serde_json::from_str(text).unwrap();
        let sketch = "/project/pages/0/layers/0/Layer";
        let empty = serde_json::json!({});
        for (path, value) in [
            ("/project".to_owned(), serde_json::json!(null)),
            ("/project/pages/0/layers/0".to_owned(), empty.clone()),
            (sketch.to_owned(), serde_json::json!(3)),
            (format!("{sketch}/sketch"), empty.clone()),
            (
                format!("{sketch}/sketch/projections"),
                serde_json::json!([3]),
            ),
            (
                format!("{sketch}/sketch/projections"),
                serde_json::json!([empty]),
            ),
        ] {
            let mut bad = good.clone();
            *bad.pointer_mut(&path).unwrap() = value;
            assert!(from_json(&bad.to_string()).is_err(), "{path}");
        }
        let mut mixed = good.clone();
        mixed.pointer_mut(sketch).unwrap()["geometry"] = serde_json::json!({});
        assert!(from_json(&mixed.to_string()).is_err());
        // An old name beside the new one in format 3 would get lost with the next save.
        let new = include_str!("../tests/fixtures/format-3-sample.json");
        let mut new: serde_json::Value = serde_json::from_str(new).unwrap();
        let part = new.pointer_mut("/project/pages/0/layers/0/Sketch").unwrap();
        part["sketch"] = serde_json::json!({});
        assert!(from_json(&new.to_string()).is_err());
        let text = to_json(&Project::sample("t")).unwrap();
        assert!(from_json(&text).is_ok());
        let text = text.replace(
            "\"source_sketch\"",
            "\"source_layer\": 1, \"source_sketch\"",
        );
        assert!(text.contains("source_layer") && from_json(&text).is_err());
        // The version number and the names must agree.
        let mut wrong = good;
        wrong["format"] = serde_json::json!(3);
        assert!(from_json(&wrong.to_string()).is_err());
    }

    #[test]
    fn hostile_format_1_files_are_refused() {
        let text = include_str!("../tests/fixtures/format-1-fills.json");
        let good: serde_json::Value = serde_json::from_str(text).unwrap();
        let elements = "/project/pages/0/layers/0/Layer/sketch/elements";
        let points = "/project/pages/0/layers/0/Layer/sketch/points";
        let max = u64::MAX;
        for (path, value) in [
            ("/project/ids/next".to_owned(), serde_json::json!(max)),
            ("/project/ids/next".to_owned(), serde_json::json!(40)),
            ("/project/ids/next".to_owned(), serde_json::json!("x")),
            (format!("{elements}/1/style"), serde_json::json!(3)),
            (format!("{elements}/1/style/fill"), serde_json::json!("red")),
            (format!("{elements}/1/id"), serde_json::json!(null)),
            (
                format!("{elements}/4/shape/Arc/end"),
                serde_json::json!(999),
            ),
            // The end of the arc at its centre.
            (format!("{points}/8/pos/y"), serde_json::json!(50.0)),
            (
                "/project/pages/0/layers/0".to_owned(),
                serde_json::json!({}),
            ),
            ("/project".to_owned(), serde_json::json!(null)),
        ] {
            let mut bad = good.clone();
            *bad.pointer_mut(&path).unwrap() = value;
            let result = from_json(&bad.to_string());
            assert!(result.is_err(), "{path}");
        }
    }

    #[test]
    fn a_line_width_that_is_not_a_number_never_reaches_a_file() {
        let mut p = Project::sample("t");
        let text = to_json(&p).unwrap();
        let wide = text.replacen("\"stroke_mm\": 0.35", "\"stroke_mm\": 1e100", 1);
        assert_ne!(text, wide);
        assert!(matches!(from_json(&wide), Err(FileError::Invalid(_))));
        let path = dir("width").join("p.sketchanova");
        save(&path, &p).unwrap();
        let sketch = p.pages[0].sketches()[0].sketch.id;
        let geometry = &mut p.pages[0].sketch_mut(sketch).unwrap().geometry;
        let id = geometry.elements[0].id;
        geometry.element_mut(id).unwrap().style.stroke_mm = f32::INFINITY;
        let copy = geometry.extract(&[id]);
        assert!(geometry.insert(&mut p.ids, &copy).is_err());
        assert!(save(&path, &p).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        // The largest id leaves no space for an edit.
        p = Project::sample("t");
        p.ids.next = u64::MAX;
        assert!(p.validate().is_err());
    }

    /// Rules 7 and 8 of the project file.
    #[test]
    fn wrong_profiles_are_refused() {
        let mut p = Project::sample("t");
        let outline = p.pages[0].sketches()[0].sketch.id;
        let edge = p.pages[0].sketch(outline).unwrap().geometry.elements[0].id;
        let Project { pages, ids, .. } = &mut p;
        let id = pages[0].create_profile(ids, outline, &[edge]).unwrap();
        let good: serde_json::Value = serde_json::from_str(&to_json(&p).unwrap()).unwrap();
        assert!(from_json(&good.to_string()).is_ok());
        let members = "/project/pages/0/layers/0/Sketch/geometry/elements/5/shape/Profile/elements";
        assert_eq!(good.pointer(members).unwrap().as_array().unwrap().len(), 5);
        for wrong in [
            serde_json::json!([]),
            serde_json::json!([edge.0, edge.0]),
            serde_json::json!([id.0]),
            serde_json::json!([9999]),
        ] {
            let mut bad = good.clone();
            *bad.pointer_mut(members).unwrap() = wrong;
            let error = from_json(&bad.to_string()).unwrap_err().to_string();
            assert!(error.contains("Rule 7"), "{error}");
        }
        // A projection of a profile.
        let source = "/project/pages/0/layers/1/Sketch/geometry/projections/0/source/Element";
        let mut bad = good.clone();
        *bad.pointer_mut(source).unwrap() = serde_json::json!(id.0);
        assert!(from_json(&bad.to_string()).is_err());
    }

    /// The project part of the file text. A direct value widens each f32.
    fn written(project: &Project) -> serde_json::Value {
        let text = serde_json::to_string(project).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    /// The first files of format 5 must open in all later versions (spec 039, FR-021).
    #[test]
    fn format_5_fixture_opens_with_its_dimensions() {
        use sketchanova_sketch::{ConstraintKind as K, ConstraintState, Ref};
        let text = include_str!("../tests/fixtures/format-5-sample.json");
        let opened = from_json(text).unwrap();
        assert_eq!(
            opened.upgraded_from,
            (FORMAT_VERSION > 5).then_some(5),
            "the fixture is format 5"
        );
        let file: serde_json::Value = serde_json::from_str(text).unwrap();
        assert_eq!(written(&opened.project), file["project"]);
        let g = &opened.project.pages[0].sketches()[0].sketch.geometry;
        let kinds: Vec<_> = g.constraints.iter().map(|c| c.kind.name()).collect();
        assert_eq!(kinds, ["Distance", "Distance", "Radius", "Radius", "Angle"]);
        for c in &g.constraints {
            assert!(c.kind.is_dimension());
            assert_eq!(g.constraint_state(c), ConstraintState::Satisfied, "{c:?}");
        }
        let places: Vec<_> = g.constraints.iter().map(|c| c.place.is_some()).collect();
        assert_eq!(places, [true, false, true, false, true]);
        assert!(matches!(
            (&g.constraints[1].kind, g.constraints[1].refs.as_slice()),
            (K::Distance(_), [Ref::Element(_), Ref::Point(_)])
        ));
    }

    #[test]
    fn format_6_keeps_pins_and_derived_dimensions() {
        let text = include_str!("../tests/fixtures/format-6-sample.json");
        let project = from_json(text).unwrap().project;
        let g = &project.pages[0].sketches()[0].sketch.geometry;
        assert!(g.constraints[0].derived);
        assert_eq!(g.fixing(g.constraints[0].id).len(), 2);
        let file: serde_json::Value = serde_json::from_str(text).unwrap();
        assert_eq!(written(&project), file["project"]);
        assert_eq!(
            from_json(&to_json(&project).unwrap()).unwrap().project,
            project
        );
        let mut old = file;
        old["format"] = 5.into();
        old["project"]["pages"][0]["layers"][0]["Sketch"]["geometry"]["constraints"][0]
            .as_object_mut()
            .unwrap()
            .remove("derived");
        let opened = from_json(&old.to_string()).unwrap();
        assert_eq!(written(&opened.project), old["project"]);
    }

    #[test]
    fn save_then_open_keeps_positions() {
        let fixture = include_str!("../tests/fixtures/format-5-sample.json");
        let project = from_json(fixture).unwrap().project;
        let path = dir("positions").join("p.sketchanova");
        save(&path, &project).unwrap();
        let opened = open(&path).unwrap();
        assert_eq!((opened.project, opened.upgraded_from), (project, None));
    }

    /// The step to format 5 changes no data.
    #[test]
    fn a_format_4_file_opens_without_a_change() {
        let text = include_str!("../tests/fixtures/format-4-sample.json");
        let file: serde_json::Value = serde_json::from_str(text).unwrap();
        let opened = from_json(text).unwrap();
        assert_eq!(opened.upgraded_from, Some(4));
        assert_eq!(written(&opened.project), file["project"]);
    }

    /// The fixture of format 1 must open in all later versions (FR-055).
    #[test]
    fn format_1_fixture_opens() {
        let o = from_json(include_str!("../tests/fixtures/format-1-sample.json")).unwrap();
        assert_eq!(o.project, Project::sample("Mounting plate"));
        assert_eq!(
            o.upgraded_from,
            (FORMAT_VERSION > 1).then_some(1),
            "the fixture is format 1"
        );
    }

    #[test]
    fn the_two_application_names_open_with_each_extension() {
        let d = dir("names");
        let project = Project::sample("t");
        let new = to_json(&project).unwrap();
        let old = new.replace("\"SketchaNova\"", "\"SketchCraft\"");
        for text in [&new, &old] {
            for name in ["p.sketchanova", "p.sketchcraft"] {
                let path = d.join(name);
                std::fs::write(&path, text).unwrap();
                let opened = open(&path).unwrap();
                assert_eq!(opened.project, project);
                assert_eq!(opened.upgraded_from, None);
                save(&path, &opened.project).unwrap();
                assert_eq!(std::fs::read_to_string(&path).unwrap(), new);
            }
        }
    }

    #[test]
    fn a_different_application_and_no_header_are_refused() {
        let good = to_json(&Project::sample("t")).unwrap();
        let line = "\"app\": \"SketchaNova\",";
        assert!(good.contains(line));
        for other in ["\"app\": \"Other\",", "\"app\": 1,", ""] {
            assert_eq!(
                from_json(&good.replace(line, other)),
                Err(FileError::NotSketchaNova)
            );
        }
    }

    #[test]
    fn sample_names_are_unique_in_each_sketch() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/samples");
        for entry in std::fs::read_dir(path).unwrap() {
            let file = entry.unwrap().path();
            if !file.extension().is_some_and(|ext| ext == "sketchanova") {
                continue;
            }
            let project = from_json(&std::fs::read_to_string(file).unwrap())
                .unwrap()
                .project;
            for page in project.pages {
                for view in page.sketches() {
                    let mut names = std::collections::BTreeSet::new();
                    for e in &view.sketch.geometry.elements {
                        assert!(names.insert(&e.name), "{}", e.name);
                        if let Some((_, n)) = e.name.rsplit_once(' ')
                            && n.bytes().all(|d| d.is_ascii_digit())
                        {
                            assert!(!n.starts_with('0'), "{}", e.name);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_old_flange_is_equal_to_the_new_flange() {
        let old = include_str!("../tests/fixtures/Flange 01.sketchcraft");
        let new = include_str!("../../../assets/samples/Flange 01.sketchanova");
        assert!(old.contains("\"app\": \"SketchCraft\""));
        assert!(new.contains("\"app\": \"SketchaNova\""));
        let (old, new) = (from_json(old).unwrap(), from_json(new).unwrap());
        let mut expected = to_json(&old.project).unwrap();
        for n in 1..=6 {
            let name = format!("Hole 0{n}");
            assert_eq!(expected.matches(&name).count(), 1);
            expected = expected.replace(&name, &format!("Hole {n}"));
        }
        assert_eq!(from_json(&expected).unwrap().project, new.project);
        assert_eq!((old.upgraded_from, new.upgraded_from), (Some(1), Some(3)));
        let svg = |p: &Project| svg::to_svg(&p.pages[0], &svg::SvgOptions::default(), |_| {});
        assert_eq!(svg(&old.project), svg(&new.project));
    }

    #[test]
    fn hostile_files_are_refused() {
        let good = to_json(&Project::sample("t")).unwrap();
        assert_eq!(
            from_json(&good.replace("\"SketchaNova\"", "\"Other\"")),
            Err(FileError::NotSketchaNova)
        );
        assert!(matches!(
            from_json(&good[..good.len() / 2]),
            Err(FileError::Damaged(_))
        ));
        assert!(matches!(
            from_json(&good.replace("\"width_mm\": 297.0", "\"width_mm\": -1.0")),
            Err(FileError::Invalid(_))
        ));
        assert!(matches!(
            from_json(r#"{"app":"SketchaNova","project":{}}"#),
            Err(FileError::Damaged(_))
        ));
    }

    #[test]
    fn a_failed_save_keeps_the_old_file() {
        let d = dir("failed");
        assert!(matches!(
            save(
                &d.join("missing").join("p.sketchanova"),
                &Project::sample("t")
            ),
            Err(FileError::Io(_))
        ));
        let path = d.join("p.sketchanova");
        std::fs::write(&path, "old").unwrap();
        // A folder in place of the temporary file makes the write fail.
        std::fs::create_dir(d.join("p.sketchanova.tmp")).unwrap();
        assert!(save(&path, &Project::sample("t")).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old");
    }

    #[test]
    fn control_drag_round_trip_keeps_format_1() {
        let mut project = Project::new("Drag");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let ids = &mut project.ids;
        let s = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let mut pt = |s: &mut Geometry, x, y| s.add_point(ids, Point::new(x, y)).unwrap();
        let (q, c, ac, st, en, pc) = (
            pt(s, 1.0, 1.0),
            pt(s, 20.0, 20.0),
            pt(s, 0.0, 30.0),
            pt(s, 10.0, 30.0),
            pt(s, 0.0, 40.0),
            pt(s, -30.0, 0.0),
        );
        let shapes = [
            Shape::Point { p: q },
            Shape::Circle {
                center: c,
                radius: 5.0,
            },
            Shape::Arc {
                center: ac,
                start: st,
                end: en,
            },
            Shape::Polygon {
                center: pc,
                radius: 10.0,
                sides: 6,
                rotation_deg: 0.0,
            },
        ];
        let mut elements: Vec<_> = shapes
            .into_iter()
            .map(|sh| s.add_element(ids, "E", sh).unwrap())
            .collect();
        elements.push(
            s.add_line(ids, Point::new(0.0, 0.0), Point::new(9.0, 0.0))
                .unwrap(),
        );
        for e in elements {
            // The last control point of each shape: a vertex, a rim point or a corner.
            let cp = *s.control_points(e).last().unwrap();
            s.drag_control(e, cp.key, Point::new(cp.pos.x + 1.5, cp.pos.y + 2.5))
                .unwrap();
        }
        project.validate().unwrap();
        let path = dir("drag").join("drag.sketchanova");
        save(&path, &project).unwrap();
        assert_eq!(FORMAT_VERSION, 7);
        let reopened = open(&path).unwrap();
        assert_eq!(reopened.upgraded_from, None);
        assert_eq!(reopened.project, project);
    }

    /// Spec 021, SC-003: each accepted deletion gives a valid project that opens again.
    #[test]
    fn random_deletions_give_valid_files() {
        use sketchanova_doc::ElementRef;
        use std::collections::BTreeSet;
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        let mut rnd = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        fn node_ids(nodes: &[sketchanova_doc::TreeNode], out: &mut Vec<sketchanova_doc::Id>) {
            for node in nodes {
                match node {
                    sketchanova_doc::TreeNode::Sketch(l) => out.push(l.id),
                    sketchanova_doc::TreeNode::Group(g) => {
                        out.push(g.id);
                        node_ids(&g.children, out);
                    }
                }
            }
        }
        let start = [Project::sample("a"), Project::showcase("b")];
        let mut project = start[0].clone();
        let (mut accepted, mut refused) = (0, 0);
        for round in 0.. {
            if accepted == 1000 {
                break;
            }
            // A page with few parts refuses most deletions, so start again.
            if round % 6 == 0 {
                project = start[rnd(2)].clone();
            }
            let at = rnd(project.pages.len());
            let page = &project.pages[at];
            let (mut nodes, mut elements) = (BTreeSet::new(), Vec::new());
            if rnd(3) == 0 {
                let mut ids = Vec::new();
                node_ids(&page.layers, &mut ids);
                nodes.extend((0..=rnd(2)).map(|_| ids[rnd(ids.len())]));
            } else {
                let sketches = page.sketches();
                let sketch = sketches[rnd(sketches.len())].sketch;
                let count = sketch.geometry.elements.len();
                if count == 0 {
                    continue;
                }
                elements.extend((0..=rnd(3)).map(|_| ElementRef {
                    sketch: sketch.id,
                    element: sketch.geometry.elements[rnd(count)].id,
                }));
            }
            match page.without(&mut sketchanova_sketch::Ids::default(), &nodes, &elements) {
                Ok(after) => {
                    assert_ne!(&after, page);
                    project.pages[at] = after;
                    accepted += 1;
                    project.validate().unwrap();
                    let text = to_json(&project).unwrap();
                    assert_eq!(from_json(&text).unwrap().project, project);
                }
                Err(_) => refused += 1,
            }
        }
        assert!(refused > 50, "{refused}");
    }
}
