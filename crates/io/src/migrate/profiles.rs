//! Format 1 → 2 (spec 019, contracts/project-file.md): a fill of a circle or a polygon becomes a
//! profile, and each arc end is on its circle. It works on the raw values, because a later change
//! of the types must not change this step.
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// The tolerance of positions in mm.
const SAME_MM: f64 = 0.001;

fn list<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>, String> {
    v.get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("The list \"{key}\" is missing."))
}

pub fn list_mut<'a>(v: &'a mut Value, key: &str) -> Result<&'a mut Vec<Value>, String> {
    v.get_mut(key)
        .and_then(Value::as_array_mut)
        .ok_or_else(|| format!("The list \"{key}\" is missing."))
}

fn id_of(v: &Value) -> Result<u64, String> {
    v.get("id")
        .and_then(Value::as_u64)
        .ok_or_else(|| "An id is missing.".into())
}

/// The largest `id` in the value and all its parts. The JSON reader limits the depth.
pub fn largest_id(v: &Value) -> u64 {
    let own = v.get("id").and_then(Value::as_u64).unwrap_or(0);
    let parts = match v {
        Value::Object(fields) => fields.values().map(largest_id).max(),
        Value::Array(items) => items.iter().map(largest_id).max(),
        _ => None,
    };
    own.max(parts.unwrap_or(0))
}

fn take_id(next: &mut u64) -> Result<u64, String> {
    let id = *next;
    *next = id
        .checked_add(1)
        .ok_or("The file has no space for new ids.")?;
    Ok(id)
}

/// Calls `f` for the value of each sketch in the tree.
fn each_sketch(
    nodes: &mut [Value],
    f: &mut dyn FnMut(&mut Value) -> Result<(), String>,
) -> Result<(), String> {
    for node in nodes {
        if let Some(sketch) = node.get_mut("Layer") {
            f(sketch)?;
        } else if let Some(group) = node.get_mut("Group") {
            each_sketch(list_mut(group, "children")?, f)?;
        } else {
            return Err("The layer tree has an unknown part.".into());
        }
    }
    Ok(())
}

pub fn fills_to_profiles(file: &mut Value) -> Result<(), String> {
    let project = file.get_mut("project").ok_or("The project is missing.")?;
    let mut next = project
        .pointer("/ids/next")
        .and_then(Value::as_u64)
        .ok_or("The next id is missing.")?;
    // Before the first new id: a wrong id of the file could be equal to it.
    if largest_id(project) >= next {
        return Err("An id is not less than the next id.".into());
    }
    for page in list_mut(project, "pages")? {
        let nodes = list_mut(page, "layers")?;
        // The points that a projection of a different sketch uses.
        let mut sources = BTreeSet::new();
        each_sketch(nodes, &mut |sketch| {
            let geometry = sketch.get("sketch").ok_or("A sketch is missing.")?;
            for p in list(geometry, "projections")? {
                sources.extend(p.pointer("/source/Point").and_then(Value::as_u64));
            }
            Ok(())
        })?;
        each_sketch(nodes, &mut |sketch| {
            let geometry = sketch.get_mut("sketch").ok_or("A sketch is missing.")?;
            sketch_to_2(geometry, &mut next, &sources)
        })?;
    }
    project["ids"]["next"] = json!(next);
    Ok(())
}

/// The step for one sketch. `next` is above all ids of the file. `sources` has the points that
/// other sketches use.
pub fn sketch_to_2(
    geometry: &mut Value,
    next: &mut u64,
    sources: &BTreeSet<u64>,
) -> Result<(), String> {
    arc_ends(geometry, next, sources)?;
    let old = std::mem::take(list_mut(geometry, "elements")?);
    let elements = list_mut(geometry, "elements")?;
    for mut e in old {
        if e.pointer("/shape/Profile").is_some() {
            return Err("A profile is not a part of this format.".into());
        }
        let style = e
            .get_mut("style")
            .and_then(Value::as_object_mut)
            .ok_or("A style is missing.")?;
        let fill = style.remove("fill").unwrap_or(Value::Null);
        let area = e.pointer("/shape/Circle").is_some() || e.pointer("/shape/Polygon").is_some();
        let linked = e.get("link").is_some_and(|l| !l.is_null());
        if fill.is_null() || !area || linked {
            elements.push(e);
            continue;
        }
        let mut profile = e.clone();
        profile["id"] = json!(take_id(next)?);
        profile["shape"] = json!({ "Profile": { "elements": [id_of(&e)?], "fill": fill } });
        e["visible"] = json!(true);
        e["locked"] = json!(false);
        elements.push(e);
        elements.push(profile);
    }
    Ok(())
}

/// Puts the end of each arc on its circle. The stored end of format 1 gives only the direction.
fn arc_ends(geometry: &mut Value, next: &mut u64, sources: &BTreeSet<u64>) -> Result<(), String> {
    let position = |geometry: &Value, id: u64| -> Result<[f64; 2], String> {
        let points = list(geometry, "points")?;
        let p = points
            .iter()
            .find(|p| p.get("id").and_then(Value::as_u64) == Some(id))
            .ok_or("An arc uses a missing point.")?;
        let at = |axis| p.pointer(axis).and_then(Value::as_f64);
        at("/pos/x")
            .zip(at("/pos/y"))
            .map(|(x, y)| [x, y])
            .ok_or_else(|| "A position is missing.".into())
    };
    for i in 0..list(geometry, "elements")?.len() {
        let Some(arc) = geometry["elements"][i].pointer("/shape/Arc") else {
            continue;
        };
        let part = |key: &str| arc.get(key).and_then(Value::as_u64);
        let (Some(center), Some(start), Some(end)) = (part("center"), part("start"), part("end"))
        else {
            return Err("An arc has a missing point.".into());
        };
        let (c, s, e) = (
            position(geometry, center)?,
            position(geometry, start)?,
            position(geometry, end)?,
        );
        let radius = (s[0] - c[0]).hypot(s[1] - c[1]);
        let d = [e[0] - c[0], e[1] - c[1]];
        let length = d[0].hypot(d[1]);
        if (length - radius).abs() <= SAME_MM {
            continue;
        }
        if length <= 1e-9 {
            return Err("An arc ends at its centre.".into());
        }
        let k = radius / length;
        let pos = json!({ "x": c[0] + k * d[0], "y": c[1] + k * d[1] });
        // A projection owns exactly the points of its copy, so its end moves in place.
        let link = geometry["elements"][i].get("link");
        let linked = link.is_some_and(|l| !l.is_null());
        let used = !linked && (sources.contains(&end) || uses(geometry, i, end)?);
        if used {
            let id = take_id(next)?;
            list_mut(geometry, "points")?.push(json!({ "id": id, "pos": pos }));
            geometry["elements"][i]["shape"]["Arc"]["end"] = json!(id);
        } else if let Some(p) = list_mut(geometry, "points")?
            .iter_mut()
            .find(|p| p.get("id").and_then(Value::as_u64) == Some(end))
        {
            p["pos"] = pos;
        }
    }
    Ok(())
}

/// True if an element other than number `except`, or a constraint, uses the point.
fn uses(geometry: &Value, except: usize, point: u64) -> Result<bool, String> {
    let has = |shape: &Value| {
        shape
            .as_object()
            .and_then(|o| o.values().next())
            .and_then(Value::as_object)
            .is_some_and(|fields| {
                ["p", "a", "b", "center", "start", "end"]
                    .iter()
                    .any(|k| fields.get(*k).and_then(Value::as_u64) == Some(point))
            })
    };
    let by_element = list(geometry, "elements")?
        .iter()
        .enumerate()
        .any(|(i, e)| i != except && e.get("shape").is_some_and(has));
    let by_constraint = list(geometry, "constraints")?.iter().any(|c| {
        c.get("refs").and_then(Value::as_array).is_some_and(|refs| {
            refs.iter()
                .any(|r| r.get("Point").and_then(Value::as_u64) == Some(point))
        })
    });
    Ok(by_element || by_constraint)
}
