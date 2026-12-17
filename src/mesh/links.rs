//! The paired half-edge arena and the link update shared by insertion,
//! deletion, splitting and connecting. A splice exchanges origin successors
//! and repairs the corresponding inverse links around the left faces.
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_verify)]
pub const INVALID: u32 = u32::MAX;

/// Index into Mesh::verts
pub type VertIdx = u32;
/// Index into Mesh::faces
pub type FaceIdx = u32;
/// Index into Mesh::edges
pub type EdgeIdx = u32;

/// Compute the symmetric half-edge index (always the other half of the pair).
#[cfg_attr(verus_keep_ghost,verus_spec(r =>
    ensures r==twin(e), r!=e, twin(r)==e,
))]
#[inline(always)]
pub fn sym(e: EdgeIdx) -> EdgeIdx {
    #[cfg(verus_keep_ghost)]
    proof! {
        assert((e ^ 1u32)!=e && ((e ^ 1u32) ^ 1u32)==e) by(bit_vector);
    }
    e ^ 1
}

#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Clone, Debug)]
pub struct HalfEdge {
    /// Next in the global edge list (even-indexed edges link to even-indexed edges,
    /// odd-indexed edges link to odd-indexed edges).
    pub next: EdgeIdx,
    /// Next edge CCW around the origin vertex.
    pub onext: EdgeIdx,
    /// Next edge CCW around the left face.
    pub lnext: EdgeIdx,
    /// Origin vertex index.
    pub org: VertIdx,
    /// Left face index.
    pub lface: FaceIdx,
    /// Active region index (INVALID if not in the edge dictionary).
    pub active_region: u32,
    /// Winding number change when crossing this edge.
    pub winding: i32,
    /// Used by edge flip (Delaunay refinement).
    pub mark: bool,
}

impl Default for HalfEdge {
    fn default() -> Self {
        Self {
            next: INVALID,
            onext: INVALID,
            lnext: INVALID,
            org: INVALID,
            lface: INVALID,
            active_region: INVALID,
            winding: 0,
            mark: false,
        }
    }
}

#[cfg(verus_keep_ghost)]
verus! {
pub open spec fn twin(e:u32)->u32 {e ^ 1u32}
pub(crate) open spec fn back(h:Seq<HalfEdge>,a:u32)->u32 {
    twin(h[a as int].onext)
}
pub(crate) open spec fn linked(h:Seq<HalfEdge>,a:u32)->bool {
    a<h.len() && back(h,a)<h.len() && h[back(h,a) as int].lnext==a
}

pub(crate) open spec fn changed(h:Seq<HalfEdge>,g:Seq<HalfEdge>,a:u32,b:u32)->bool {
    &&& h.len()==g.len()
    &&& forall|i:int| 0<=i<h.len() ==> {
        let x=h[i];
        let y=#[trigger] g[i];
        &&& y.onext==(if i==a {h[b as int].onext} else if i==b {h[a as int].onext} else {x.onext})
        &&& y.lnext==(if i==back(h,a) {b} else if i==back(h,b) {a} else {x.lnext})
        &&& y.org==x.org && y.lface==x.lface && y.next==x.next
        &&& y.mark==x.mark && y.winding==x.winding && y.active_region==x.active_region
    }
}
}

#[cfg_attr(verus_keep_ghost,verus_spec(
    requires linked(old(edges)@,a), linked(old(edges)@,b),
    ensures changed(old(edges)@,final(edges)@,a,b),
        forall|i:u32| #[trigger] linked(old(edges)@,i) ==> linked(final(edges)@,i),
))]
pub(super) fn do_splice(edges: &mut [HalfEdge], a: EdgeIdx, b: EdgeIdx) {
    let a_onext = edges[a as usize].onext;
    let b_onext = edges[b as usize].onext;
    edges[(a_onext ^ 1) as usize].lnext = b;
    edges[(b_onext ^ 1) as usize].lnext = a;
    edges[a as usize].onext = b_onext;
    edges[b as usize].onext = a_onext;
}

/// Allocate only complete even/odd pairs below the reserved null index.
#[cfg_attr(verus_keep_ghost,verus_spec(r =>
    ensures r.is_some()==(len%2==0 && len+1<INVALID),
        r matches Some((a,b)) ==> a==len && b==len+1 && b<INVALID && twin(a)==b && twin(b)==a,
))]
pub(super) fn pair(len: usize) -> Option<(u32, u32)> {
    if len % 2 != 0 || len >= (INVALID - 1) as usize {
        return None;
    }
    let a = len as u32;
    let b = sym(a);
    #[cfg(verus_keep_ghost)]
    proof! {
        assert forall|x:u32| x%2==0 implies (x ^ 1u32)==x+1 by {
            assert(x%2u32==0u32 ==> (x ^ 1u32)==add(x,1u32)) by(bit_vector);
        }
    }
    Some((a, b))
}

#[cfg(verus_keep_ghost)]
verus! {
pub(crate) open spec fn step(h:Seq<HalfEdge>,a:u32,k:nat)->Option<u32>
    decreases k
{
    if k==0 { Some(a) } else {
        match step(h,a,(k-1) as nat) {
            Some(i) if i<h.len() => Some(h[i as int].lnext),
            _ => None,
        }
    }
}

pub(crate) open spec fn first(h:Seq<HalfEdge>,a:u32,k:nat)->bool {
    0<k<=h.len() && step(h,a,k)==Some(a) &&
        forall|j:nat| 0<j<k ==> #[trigger] step(h,a,j)!=Some(a)
}

proof fn stopped(h:Seq<HalfEdge>,a:u32,k:nat,j:nat)
    requires k<j, step(h,a,k) matches Some(i) && i>=h.len(),
    ensures step(h,a,j)==None,
    decreases j-k
{
    if j>k+1 {stopped(h,a,k,(j-1) as nat);}
}
}

// Malformed public arenas may contain a lasso or a dangling index. A
// face cannot use more edges than the entire arena. No visited array is
// needed to distinguish a first return from an invalid traversal.
#[cfg_attr(verus_keep_ghost,verus_spec(r =>
    ensures forall|k:usize| #[trigger] first(h@,a,k as nat)==(r==Some(k)),
        r matches Some(k) ==> first(h@,a,k as nat),
))]
pub(super) fn count(h: &[HalfEdge], a: u32) -> Option<usize> {
    let mut i = a;
    let mut k = 0;
    #[cfg_attr(verus_keep_ghost,verus_spec(
        invariant k<=h.len(), step(h@,a,k as nat)==Some(i),
            forall|j:nat| 0<j<=k ==> #[trigger] step(h@,a,j)!=Some(a),
        decreases h.len()-k
    ))]
    while k < h.len() {
        if i as usize >= h.len() {
            #[cfg(verus_keep_ghost)]
            proof! {
                assert forall|j:usize| !#[trigger] first(h@,a,j as nat) by {
                    if j>k {stopped(h@,a,k as nat,j as nat);}
                }
            }
            return None;
        }
        i = h[i as usize].lnext;
        k += 1;
        if i == a {
            return Some(k);
        }
    }
    None
}

// The shared edge disappears from both boundary walks.
#[cfg_attr(verus_keep_ghost,verus_spec(ok =>
    requires left>0,right>0,
    ensures ok==(left+right-2<=limit),
))]
pub(super) fn fits(left: usize, right: usize, limit: usize) -> bool {
    left - 1 <= limit && right - 1 <= limit - (left - 1)
}
