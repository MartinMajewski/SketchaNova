//! The chain of migration steps between format versions (research D9; contracts/project-file.md,
//! "Format version and migration"). Never change or remove an old step.
use crate::FileError;
use serde_json::Value;

pub(crate) mod natural;
pub(crate) mod profiles;
mod sketches;

/// Changes the raw file value of one format version to the next version.
pub type Step = fn(&mut Value) -> Result<(), String>;

/// Entry `i` changes format `i + 1` to format `i + 2`. Format 1 needs no step.
pub const MIGRATIONS: &[Step] = &[
    profiles::fills_to_profiles,
    sketches::layers_to_sketches,
    natural::natural_profiles,
    dimension_positions,
    derived_dimensions,
    polygon_constraints,
];

/// Format 5 adds the optional position of a dimension (spec 039). The data does not change.
fn dimension_positions(_: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Format 6 adds the optional derived mark. No conversion is necessary.
fn derived_dimensions(_: &mut Value) -> Result<(), String> {
    Ok(())
}

/// Format 7 adds the polygon constraint. Earlier geometry stays the same.
fn polygon_constraints(_: &mut Value) -> Result<(), String> {
    Ok(())
}

/// The format version that this application writes. It follows from the step list.
pub const FORMAT_VERSION: u32 = MIGRATIONS.len() as u32 + 1;

/// Applies the steps from format `from` to the last format of `steps`, in sequence.
pub fn migrate(value: &mut Value, from: u32, steps: &[Step]) -> Result<(), FileError> {
    let first = usize::try_from(from.saturating_sub(1)).unwrap_or(usize::MAX);
    for (i, step) in steps.iter().enumerate().skip(first) {
        step(value).map_err(|reason| FileError::Migration {
            from: u32::try_from(i + 1).unwrap_or(u32::MAX),
            reason,
        })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::from_json;

    /// Test steps: each adds its target version to the list `trail`.
    fn to_2(v: &mut Value) -> Result<(), String> {
        push(v, 2)
    }
    fn to_3(v: &mut Value) -> Result<(), String> {
        push(v, 3)
    }
    fn push(v: &mut Value, n: u64) -> Result<(), String> {
        v["trail"]
            .as_array_mut()
            .ok_or("no trail")?
            .push(Value::from(n));
        Ok(())
    }
    fn broken(_: &mut Value) -> Result<(), String> {
        Err("The test step failed.".into())
    }

    fn trail(from: u32) -> Vec<Value> {
        let mut v = serde_json::json!({ "trail": [] });
        migrate(&mut v, from, &[to_2, to_3]).unwrap();
        v["trail"].as_array().unwrap().clone()
    }

    #[test]
    fn steps_run_in_sequence_from_the_file_version() {
        assert_eq!(trail(1), [Value::from(2), Value::from(3)]);
        assert_eq!(trail(2), [Value::from(3)]);
        assert!(trail(3).is_empty());
    }

    #[test]
    fn a_failed_step_gives_its_version() {
        let mut v = serde_json::json!({ "trail": [] });
        assert_eq!(
            migrate(&mut v, 1, &[to_2, broken]),
            Err(FileError::Migration {
                from: 2,
                reason: "The test step failed.".into()
            })
        );
    }

    #[test]
    fn newer_and_bad_versions_are_refused() {
        let newer = format!(
            r#"{{"format":{},"app":"SketchaNova","project":{{}}}}"#,
            FORMAT_VERSION + 1
        );
        let err = from_json(&newer).unwrap_err();
        assert_eq!(
            err,
            FileError::Newer {
                file: FORMAT_VERSION + 1,
                supported: FORMAT_VERSION
            }
        );
        // The message gives both numbers (SC-007).
        let text = err.to_string();
        assert!(text.contains(&format!("version {}", FORMAT_VERSION + 1)));
        assert!(text.contains(&format!("version {FORMAT_VERSION}")));
        for format in ["", r#""format":"1","#, r#""format":1.5,"#, r#""format":0,"#] {
            let text = format!(r#"{{{format}"app":"SketchaNova","project":{{}}}}"#);
            assert!(
                matches!(from_json(&text), Err(FileError::Damaged(_))),
                "{text}"
            );
        }
    }
}
