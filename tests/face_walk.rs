//! Public mesh traversal with valid and damaged half-edge links.
use tess2_rust::mesh::{Mesh, INVALID};

#[test]
fn dangling_face_link_has_no_vertex_count() {
    let mut mesh = Mesh::new();
    let edge = mesh.make_edge().unwrap();
    let face = mesh.edges[edge as usize].lface;
    assert_eq!(mesh.count_face_verts(face), 2);
    mesh.edges[edge as usize].lnext = INVALID;
    assert_eq!(mesh.count_face_verts(face), 0);
}

#[test]
fn walk_rejects_a_cycle_that_excludes_its_start() {
    let mut mesh = Mesh::new();
    let edge = mesh.make_edge().unwrap();
    let face = mesh.edges[edge as usize].lface;
    mesh.faces[face as usize].an_edge = edge;
    mesh.edges[(edge ^ 1) as usize].lnext = edge ^ 1;
    assert_eq!(mesh.count_face_verts(face), 0);
    assert_eq!(mesh.count_face_verts(INVALID), 0);
}

#[test]
fn splice_preserves_inverse_links_through_a_join_and_split() {
    let mut mesh = Mesh::new();
    let a = mesh.make_edge().unwrap();
    let b = mesh.make_edge().unwrap();
    for _ in 0..2 {
        assert!(mesh.splice(a, b));
        for e in [a, a ^ 1, b, b ^ 1] {
            let next = mesh.edges[e as usize].lnext;
            assert_eq!(mesh.lprev(next), e);
            let around = mesh.edges[e as usize].onext;
            assert_eq!(mesh.oprev(around), e);
        }
    }
}

#[test]
fn incomplete_pair_arena_cannot_allocate_an_edge() {
    let mut mesh = Mesh::new();
    mesh.edges.push(Default::default());
    let before = (mesh.edges.len(), mesh.faces.len(), mesh.verts.len());
    assert!(mesh.make_edge().is_none());
    assert_eq!(
        before,
        (mesh.edges.len(), mesh.faces.len(), mesh.verts.len())
    );
}
