use sketchanova_io::{from_json, geometry_from_text, geometry_to_text, to_json};
use sketchanova_sketch::{
    ConstraintKind, ConstraintState, Geometry, Id, Ids, PolygonCircle, Ref, Shape,
};
const FILE: &str = include_str!("fixtures/format-7-sample.json");

#[test]
fn polygon_file_and_clipboard() {
    let opened = from_json(FILE).unwrap();
    assert_eq!(opened.upgraded_from, None);
    let project = opened.project;
    assert_eq!(
        from_json(&to_json(&project).unwrap()).unwrap().project,
        project
    );
    let g = &project.pages[0].sketches()[0].sketch.geometry;
    let c = &g.constraints[0];
    assert_eq!(
        c.kind,
        ConstraintKind::Polygon {
            circle: PolygonCircle::Inner,
            locked: true
        }
    );
    assert_eq!(c.place, Some([12., 8.]));
    assert_eq!(g.constraint_state(c), ConstraintState::Satisfied);
    let text = geometry_to_text(g);
    assert!(text.contains("\"sketchanova_geometry\":6"));
    assert_eq!(geometry_from_text(&text).unwrap().unwrap(), *g);
}
#[test]
fn incorrect_references() {
    let project = from_json(FILE).unwrap().project;
    let original = &project.pages[0].sketches()[0].sketch.geometry;
    let check = |g: &Geometry| {
        let mut bad = project.clone();
        let page = &mut bad.pages[0];
        let id = page.sketches()[0].sketch.id;
        page.sketch_mut(id).unwrap().geometry = g.clone();
        assert!(bad.validate().is_err());
        let mut file: serde_json::Value = serde_json::from_str(FILE).unwrap();
        file["project"] = serde_json::to_value(&bad).unwrap();
        assert!(from_json(&file.to_string()).is_err());
        let clip = serde_json::json!({"sketchanova_geometry":6,"sketch":g});
        assert!(geometry_from_text(&clip.to_string()).unwrap().is_err());
        assert!(Geometry::default().insert(&mut Ids::default(), g).is_err());
    };
    let refs = &original.constraints[0].refs;
    for len in [0, 1, 2, 3, 5, 6, 66] {
        let mut g = original.clone();
        g.constraints[0].refs.resize(len, refs[1]);
        check(&g);
    }
    for i in 0..refs.len() {
        for r in refs
            .iter()
            .copied()
            .chain([Ref::Element(Id(999)), Ref::Point(original.points[0].id)])
        {
            if r != refs[i] {
                let mut g = original.clone();
                g.constraints[0].refs[i] = r;
                check(&g);
            }
        }
    }
    let mut g = original.clone();
    g.constraints[0].refs.swap(1, 2);
    check(&g);
    let mut g = original.clone();
    let Ref::Element(id) = refs[1] else {
        unreachable!()
    };
    let Shape::Line { a, b } = &mut g.element_mut(id).unwrap().shape else {
        unreachable!()
    };
    std::mem::swap(a, b);
    check(&g);
}
