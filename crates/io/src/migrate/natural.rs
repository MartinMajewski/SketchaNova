//! Format 3 → 4 (spec 031, plan "File conversion"): the fill goes from the profile shape to its
//! element, and a circle or a polygon takes the place of a profile that has no other element. It
//! works on the raw values, because a later change of the types must not change this step.
use super::profiles::list_mut;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn id_of(e: &Value) -> Result<u64, String> {
    let id = e.get("id").and_then(Value::as_u64);
    id.ok_or_else(|| "An element has no id.".into())
}

fn flag(e: &Value, key: &str) -> Result<bool, String> {
    let value = e.get(key).and_then(Value::as_bool);
    value.ok_or_else(|| format!("An element has no state \"{key}\"."))
}

/// The element ids of a profile. `None` for all other elements.
fn members(e: &Value) -> Result<Option<Vec<u64>>, String> {
    let Some(profile) = e.pointer("/shape/Profile") else {
        return Ok(None);
    };
    let ids = profile.get("elements").and_then(Value::as_array);
    let ids = ids.ok_or("A profile has no elements.")?;
    let ids = ids.iter().map(Value::as_u64).collect::<Option<Vec<_>>>();
    ids.map(Some).ok_or_else(|| "A profile is damaged.".into())
}

/// The step for one sketch. The clipboard uses it also.
pub fn geometry_to_4(geometry: &mut Value) -> Result<(), String> {
    let elements = list_mut(geometry, "elements")?;
    let mut closed = BTreeSet::new();
    for e in elements.iter_mut() {
        if e.get("fill").is_some() {
            return Err("A fill of an element is not a part of this format.".into());
        }
        if e.pointer("/shape/Circle").is_some() || e.pointer("/shape/Polygon").is_some() {
            closed.insert(id_of(e)?);
        }
        let profile = e.pointer_mut("/shape/Profile");
        let fill = profile
            .and_then(Value::as_object_mut)
            .and_then(|p| p.remove("fill"));
        if let Some(fill) = fill.filter(|f| !f.is_null()) {
            e["fill"] = fill;
        }
    }
    // The profiles that have only this closed shape, back to front, and the shapes that are also
    // in a different profile.
    let mut single: BTreeMap<u64, Vec<Value>> = BTreeMap::new();
    let mut shared = BTreeSet::new();
    let mut gone = BTreeSet::new();
    for e in elements.iter() {
        let Some(ids) = members(e)? else { continue };
        match ids[..] {
            [one] if closed.contains(&one) => {
                gone.insert(id_of(e)?);
                single.entry(one).or_default().push(e.clone());
            }
            _ => shared.extend(ids),
        }
    }
    // The shape goes to the position of its front profile, so it has the number of this profile.
    let mut moved = BTreeMap::new();
    for e in elements.iter_mut() {
        let id = id_of(e)?;
        let Some(profiles) = single.get(&id) else {
            continue;
        };
        let Some(front) = profiles.last() else {
            continue;
        };
        for p in profiles {
            e["locked"] = json!(flag(e, "locked")? || flag(p, "locked")?);
        }
        let shown = flag(front, "visible")?;
        let line = flag(e, "visible")?;
        let fill = front.get("fill").cloned();
        let in_other = shared.contains(&id);
        if !in_other {
            e["name"] = front.get("name").cloned().ok_or("A profile has no name.")?;
            e["visible"] = json!(shown && line);
        }
        if let Some(fill) = fill.filter(|_| shown || !in_other) {
            e["fill"] = fill;
            if shown && !line {
                // Only the line was hidden, so only the fill shows.
                e["visible"] = json!(true);
                let alpha = e.pointer_mut("/style/stroke/3");
                *alpha.ok_or("A line colour is damaged.")? = json!(0);
            }
        }
        if !in_other {
            moved.insert(id_of(front)?, e.clone());
        }
    }
    let placed: BTreeSet<u64> = moved.values().map(id_of).collect::<Result<_, _>>()?;
    for e in std::mem::take(elements) {
        let id = id_of(&e)?;
        if let Some(shape) = moved.remove(&id) {
            elements.push(shape);
        } else if !gone.contains(&id) && !placed.contains(&id) {
            elements.push(e);
        }
    }
    Ok(())
}

fn tree(nodes: &mut [Value]) -> Result<(), String> {
    for node in nodes {
        if let Some(group) = node.get_mut("Group") {
            tree(list_mut(group, "children")?)?;
        } else if let Some(sketch) = node.get_mut("Sketch") {
            geometry_to_4(sketch.get_mut("geometry").ok_or("A sketch is missing.")?)?;
        } else {
            return Err("The layer tree has an unknown part.".into());
        }
    }
    Ok(())
}

pub fn natural_profiles(file: &mut Value) -> Result<(), String> {
    let project = file.get_mut("project").ok_or("The project is missing.")?;
    for page in list_mut(project, "pages")? {
        tree(list_mut(page, "layers")?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{from_json, to_json};
    use sketchanova_doc::{Element, Project};
    use sketchanova_sketch::Geometry;

    fn file() -> Project {
        let text = include_str!("../../tests/fixtures/format-3-fills.json");
        let opened = from_json(text).unwrap();
        assert_eq!(opened.upgraded_from, Some(3));
        opened.project
    }

    fn named<'a>(g: &'a Geometry, name: &str) -> &'a Element {
        let mut found = g.elements.iter().filter(|e| e.name == name);
        let first = found.next().unwrap_or_else(|| panic!("no {name}"));
        assert!(found.next().is_none(), "two rows with the name {name}");
        first
    }

    /// Spec 031, story 4: each rule of the plan, "File conversion".
    #[test]
    fn a_closed_shape_takes_the_place_of_its_profile() {
        let project = file();
        let g = &project.pages[0].sketches()[0].sketch.geometry;
        let kind = |name: &str| named(g, name).shape.kind();
        assert_eq!(
            (kind("Badge"), kind("Locked hexagon")),
            ("Circle", "Polygon")
        );
        assert_eq!(named(g, "Badge").fill, Some([255, 0, 0, 128]));
        let hexagon = named(g, "Locked hexagon");
        assert!(hexagon.locked && hexagon.visible && hexagon.fill.is_none());
        // Only the line was hidden.
        let no_line = named(g, "No line");
        assert!(no_line.visible && no_line.fill.is_some());
        assert_eq!(no_line.style.stroke[3], 0);
        let hidden = named(g, "Hidden");
        assert!(!hidden.visible && hidden.fill.is_some() && hidden.style.stroke[3] == 255);
        // A composed profile stays. Its bore keeps its name and gets the fill of its own profile.
        assert_eq!(named(g, "Ring").members().len(), 2);
        assert_eq!(named(g, "Plate").members().len(), 5);
        assert!(named(g, "Plate").members().contains(&named(g, "Bore").id));
        assert_eq!(named(g, "Bore").fill, Some([200, 0, 200, 255]));
        let composed = g.elements.iter().filter(|e| e.is_composed());
        assert_eq!(composed.count(), 2);
        // The new file opens without a change.
        let again = from_json(&to_json(&project).unwrap()).unwrap();
        assert_eq!((again.upgraded_from, again.project), (None, project));
    }

    /// The raw elements of one sketch: a line 1, a circle 2, and `profiles` with an id, the
    /// elements, the visible state and the fill.
    fn step(line: bool, profiles: &[(u64, &[u64], bool, bool)]) -> Vec<(u64, bool, bool, bool)> {
        use serde_json::{Value, json};
        let base = |id: u64, shape: Value, visible: bool| {
            json!({ "id": id, "name": id.to_string(), "shape": shape, "visible": visible,
                "locked": false, "style": { "stroke": [1, 2, 3, 255] } })
        };
        let mut elements = vec![
            base(1, json!({ "Line": {} }), true),
            base(2, json!({ "Circle": {} }), line),
        ];
        for &(id, members, visible, fill) in profiles {
            let fill = fill.then_some([9, 9, 9, id]);
            let shape = json!({ "Profile": { "elements": members, "fill": fill } });
            elements.push(base(id, shape, visible));
            elements.push(base(id + 100, json!({ "Line": {} }), true));
        }
        let mut geometry = json!({ "elements": elements });
        super::geometry_to_4(&mut geometry).unwrap();
        let row = |e: &Value| {
            let clear = e.pointer("/style/stroke/3") == Some(&json!(0));
            let fill = e.get("fill").is_some();
            (
                e["id"].as_u64().unwrap(),
                e["visible"] == json!(true),
                fill,
                clear,
            )
        };
        geometry["elements"]
            .as_array()
            .unwrap()
            .iter()
            .map(row)
            .collect()
    }

    #[test]
    fn the_position_and_the_states_follow_the_front_profile() {
        let line = |id| (id, true, false, false);
        // The circle goes to the position of the profile.
        assert_eq!(
            step(true, &[(10, &[2], true, true)]),
            [line(1), (2, true, true, false), line(110)]
        );
        // Two profiles for one shape: the front one applies.
        assert_eq!(
            step(true, &[(10, &[2], true, true), (20, &[2], true, true)]),
            [line(1), line(110), (2, true, true, false), line(120)]
        );
        // A hidden line without a fill shows nothing.
        let hidden = step(false, &[(10, &[2], true, false)]);
        assert_eq!(hidden[1], (2, false, false, false));
        // A shared circle keeps its position. A hidden fill does not become visible.
        for shown in [true, false] {
            let rows = step(true, &[(10, &[1, 2], true, false), (20, &[2], shown, true)]);
            assert_eq!(rows[1], (2, true, shown, false));
            assert_eq!(rows.len(), 5);
        }
    }

    #[test]
    fn damaged_files_are_refused() {
        let good = include_str!("../../tests/fixtures/format-3-fills.json");
        let good: serde_json::Value = serde_json::from_str(good).unwrap();
        let elements = "/project/pages/0/layers/0/Sketch/geometry/elements";
        for (path, value) in [
            (elements.to_owned(), serde_json::json!(3)),
            (format!("{elements}/0/id"), serde_json::json!("x")),
            (
                format!("{elements}/0/fill"),
                serde_json::json!([1, 2, 3, 4]),
            ),
            (format!("{elements}/0/visible"), serde_json::json!(null)),
            (
                format!("{elements}/1/shape/Profile/elements"),
                serde_json::json!(["x"]),
            ),
            (
                format!("{elements}/1/shape/Profile/fill"),
                serde_json::json!("red"),
            ),
        ] {
            let mut bad = good.clone();
            let (parent, key) = path.rsplit_once('/').unwrap();
            bad.pointer_mut(parent).unwrap()[key] = value;
            assert!(from_json(&bad.to_string()).is_err(), "{path}");
        }
        // A new file has no profile with one closed shape, and no fill of a line.
        let new = to_json(&file()).unwrap();
        let mut new: serde_json::Value = serde_json::from_str(&new).unwrap();
        let list = new.pointer_mut(elements).unwrap().as_array_mut().unwrap();
        let line = list.iter_mut().find(|e| e["shape"].get("Line").is_some());
        line.unwrap()["fill"] = serde_json::json!([1, 2, 3, 4]);
        let error = from_json(&new.to_string()).unwrap_err().to_string();
        assert!(error.contains("cannot have a fill"), "{error}");
    }
}
