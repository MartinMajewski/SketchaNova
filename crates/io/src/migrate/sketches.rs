//! Format 2 → 3 (spec 023, contracts/project-file.md): a layer gets the name "sketch". Only names
//! change. It works on the raw values, because a later change of the types must not change this
//! step.
use super::profiles::list_mut;
use serde_json::{Map, Value};

fn rename(fields: &mut Map<String, Value>, old: &str, new: &str) -> Result<(), String> {
    if fields.contains_key(new) {
        return Err(format!("The name \"{new}\" is not a part of this format."));
    }
    let value = fields
        .remove(old)
        .ok_or_else(|| format!("The part \"{old}\" is missing."))?;
    fields.insert(new.into(), value);
    Ok(())
}

fn fields<'a>(v: &'a mut Value, what: &str) -> Result<&'a mut Map<String, Value>, String> {
    v.as_object_mut()
        .ok_or_else(|| format!("The {what} is damaged."))
}

fn tree(nodes: &mut [Value]) -> Result<(), String> {
    for node in nodes {
        if let Some(group) = node.get_mut("Group") {
            tree(list_mut(group, "children")?)?;
            continue;
        }
        let Some(layer) = node.get_mut("Layer") else {
            return Err("The layer tree has an unknown part.".into());
        };
        let geometry = layer.get_mut("sketch").ok_or("A sketch is missing.")?;
        for projection in list_mut(geometry, "projections")? {
            let projection = fields(projection, "projection")?;
            rename(projection, "source_layer", "source_sketch")?;
        }
        rename(fields(layer, "sketch")?, "sketch", "geometry")?;
        rename(fields(node, "sketch")?, "Layer", "Sketch")?;
    }
    Ok(())
}

pub fn layers_to_sketches(file: &mut Value) -> Result<(), String> {
    let project = file.get_mut("project").ok_or("The project is missing.")?;
    for page in list_mut(project, "pages")? {
        tree(list_mut(page, "layers")?)?;
    }
    Ok(())
}
