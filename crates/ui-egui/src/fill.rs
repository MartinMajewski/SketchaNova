//! The fill of a profile on the canvas (spec 019, research R4). egui fills only convex shapes.
use egui::{Color32, Mesh, Pos2, epaint::Vertex, epaint::WHITE_UV};
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillTessellator, FillVertex, VertexBuffers, math::point,
    path::Path,
};

/// The even-odd area of the closed outlines in screen points. `None` if a position is not a
/// number.
// shortcut: triangles in each frame, add a cache when a page has more than 1 000 filled profiles.
pub(crate) fn mesh(rings: &[Vec<Pos2>], color: Color32) -> Option<Mesh> {
    // The library stops a debug build at such a position.
    if rings.iter().flatten().any(|p| !p.is_finite()) {
        return None;
    }
    let mut path = Path::builder();
    for ring in rings {
        let (first, rest) = ring.split_first()?;
        path.begin(point(first.x, first.y));
        for p in rest {
            path.line_to(point(p.x, p.y));
        }
        path.end(true);
    }
    let mut out: VertexBuffers<Vertex, u32> = VertexBuffers::new();
    let vertex = |v: FillVertex| {
        let p = v.position();
        Vertex {
            pos: Pos2::new(p.x, p.y),
            uv: WHITE_UV,
            color,
        }
    };
    FillTessellator::new()
        .tessellate_path(
            &path.build(),
            &FillOptions::even_odd(),
            &mut BuffersBuilder::new(&mut out, vertex),
        )
        .ok()?;
    Some(Mesh {
        indices: out.indices,
        vertices: out.vertices,
        ..Mesh::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(mesh: &Mesh) -> f32 {
        let at = |i: u32| mesh.vertices[i as usize].pos;
        mesh.indices
            .chunks(3)
            .map(|t| {
                let (u, v) = (at(t[1]) - at(t[0]), at(t[2]) - at(t[0]));
                (u.x * v.y - u.y * v.x).abs() / 2.0
            })
            .sum()
    }

    fn ring(points: &[(f32, f32)]) -> Vec<Pos2> {
        points.iter().map(|&(x, y)| Pos2::new(x, y)).collect()
    }

    fn square(a: f32, b: f32) -> Vec<Pos2> {
        ring(&[(a, a), (b, a), (b, b), (a, b)])
    }

    #[test]
    fn concave_shapes_holes_and_crossed_outlines_have_the_correct_area() {
        let l = ring(&[
            (0.0, 0.0),
            (50.0, 0.0),
            (50.0, 10.0),
            (10.0, 10.0),
            (10.0, 50.0),
            (0.0, 50.0),
        ]);
        let bow_tie = ring(&[(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)]);
        for (rings, want) in [
            (vec![l], 900.0),
            (vec![square(0.0, 100.0), square(25.0, 75.0)], 7500.0),
            (
                vec![square(0.0, 100.0), square(25.0, 75.0), square(40.0, 60.0)],
                7900.0,
            ),
            (vec![bow_tie], 50.0),
        ] {
            let mesh = mesh(&rings, Color32::RED).unwrap();
            assert!((area(&mesh) - want).abs() < 0.01, "{want}");
        }
        assert!(
            mesh(
                &[ring(&[(f32::NAN, 0.0), (1.0, 0.0), (1.0, 1.0)])],
                Color32::RED
            )
            .is_none()
        );
    }
}
