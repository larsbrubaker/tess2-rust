//! Tessellation output layout, corner records and GLU client numbering.
//! The caller owns the floating-point coordinates and the mesh traversal.
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost,verus_spec(r =>
    ensures r.is_some()==(n*w<=limit), r matches Some(x) ==> x==n*w && x<=limit,
))]
fn length(n: usize, w: usize, limit: usize) -> Option<usize> {
    match n.checked_mul(w) {
        Some(x) if x <= limit => Some(x),
        _ => None,
    }
}

// The capacity limit for each Vec is isize::MAX bytes. Connected
// polygons have two rows of u32 entries but just one row of edge flags.
#[cfg_attr(verus_keep_ghost,verus_spec(r =>
    ensures r matches Some((stride,elements,flags)) ==> (
        width>=3 && stride==(if connected {2*width} else {width as int}) &&
        elements==faces*stride && flags==faces*width &&
        elements<=isize::MAX/4 && flags<=isize::MAX),
        r.is_some()==(width>=3 && (if connected {2*width} else {width as int})<=isize::MAX/4 &&
          faces*(if connected {2*width} else {width as int})<=isize::MAX/4 && faces*width<=isize::MAX),
))]
pub(crate) fn polygon_layout(
    faces: usize,
    width: usize,
    connected: bool,
) -> Option<(usize, usize, usize)> {
    if width < 3 {
        return None;
    }
    let limit = isize::MAX as usize / 4;
    let stride = length(if connected { 2 } else { 1 }, width, limit)?;
    let elements = length(faces, stride, limit)?;
    let flags = length(faces, width, isize::MAX as usize)?;
    Some((stride, elements, flags))
}

#[cfg_attr(verus_keep_ghost,verus_spec(r =>
    ensures r.is_some()==(2<=size<=3 && n*size<=isize::MAX/8),
        r matches Some(x) ==> x==n*size && x<=isize::MAX/8 && 2<=size<=3,
))]
pub(crate) fn coordinates(n: usize, size: usize) -> Option<usize> {
    if !(2..=3).contains(&size) {
        return None;
    }
    length(n, size, isize::MAX as usize / 8)
}

// A polygon's primary row and optional neighbor row share one slice.
// Only the slots owned by this corner are changed. Unwritten padding
// remains TESS_UNDEF in both rows, with a zero boundary flag.
#[cfg_attr(verus_keep_ghost,verus_spec(
    requires i<old(flags).len(), old(row).len()==old(flags).len() || old(row).len()==2*old(flags).len(),
    ensures final(flags)@==old(flags)@.update(i as int,if neighbor==u32::MAX {1u8} else {0u8}),
        final(row)@==(if old(row).len()==old(flags).len() {
            old(row)@.update(i as int,vertex)
        } else {
            old(row)@.update(i as int,vertex).update(old(flags).len()+i,neighbor)
        }),
))]
pub(crate) fn corner(row: &mut [u32], flags: &mut [u8], i: usize, vertex: u32, neighbor: u32) {
    row[i] = vertex;
    flags[i] = if neighbor == u32::MAX { 1 } else { 0 };
    if row.len() > flags.len() {
        row[flags.len() + i] = neighbor;
    }
}

/// One emitted triangle corner (agg-sharp `CachedTesselator.RenderIndices`).
#[cfg_attr(verus_keep_ghost, verus_verify)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RenderIndex {
    /// Index into [`RenderOrder::vertices`] (GLU's client index).
    pub index: u32,
    /// The edge from this corner to the next corner of the same triangle is
    /// on the polygon's outline (the edge flag in force when GLU emitted the
    /// corner).
    pub is_edge: bool,
}

#[cfg(verus_keep_ghost)]
verus! {
// Reverse the triangle sequence while retaining each triangle's local
// winding. Applying the permutation twice restores every corner.
pub(crate) open spec fn source(n:int,i:int)->int {
    n-3-3*(i/3)+i%3
}

pub(crate) proof fn permutation(n:int,i:int)
    requires n%3==0,0<=i<n,
    ensures 0<=source(n,i)<n, source(n,source(n,i))==i,
        source(n,i)%3==i%3, source(n,i)/3==n/3-1-i/3,
{}

pub(crate) open spec fn valid(e:Seq<u32>,f:Seq<u8>,c:Seq<u32>,n:int)->bool{
    &&& e.len()==f.len() && e.len()%3==0
    &&& forall|i:int| 0<=i<e.len() ==> (#[trigger] e[i])<c.len() && e[i]!=u32::MAX
        && c[e[i] as int]<n && c[e[i] as int]!=u32::MAX && f[i]<=1
}

pub(crate) open spec fn emitted(e:Seq<u32>,f:Seq<u8>,c:Seq<u32>,n:int,r:Seq<RenderIndex>)->bool{
    r.len()<=e.len() && forall|i:int| 0<=i<r.len() ==> {
        let j=source(e.len() as int,i);
        let x=#[trigger] r[i];
        &&& x.index<n
        &&& x.index==c[e[j] as int]
        &&& x.is_edge==(f[j]==1)
    }
}
}

#[cfg_attr(verus_keep_ghost,verus_spec(result =>
    ensures result.is_some()==valid(e@,f@,c@,n as int),
        result matches Some(r) ==> r@.len()==e.len() && emitted(e@,f@,c@,n as int,r@),
))]
pub(crate) fn render(e: &[u32], f: &[u8], c: &[u32], n: usize) -> Option<Vec<RenderIndex>> {
    if e.len() != f.len() || e.len() % 3 != 0 {
        return None;
    }
    let mut r = Vec::with_capacity(e.len());
    let mut i = 0usize;
    #[cfg_attr(verus_keep_ghost,verus_spec(
        invariant i==r@.len()<=e.len()==f.len(), e.len()%3==0,
            emitted(e@,f@,c@,n as int,r@),
            forall|k:int| 0<=k<e.len() && source(e.len() as int,k)<i ==> (
                (#[trigger] e@[k])<c.len() && e@[k]!=u32::MAX && c@[e@[k] as int]<n
                && c@[e@[k] as int]!=u32::MAX && f@[k]<=1),
        decreases e.len()-i
    ))]
    while i < e.len() {
        #[cfg(verus_keep_ghost)]
        proof! { permutation(e.len() as int,i as int); }
        let j = e.len() - 3 - 3 * (i / 3) + i % 3;
        let id = e[j];
        if id == u32::MAX || id as usize >= c.len() || f[j] > 1 {
            return None;
        }
        let index = c[id as usize];
        if index == u32::MAX || index as usize >= n {
            return None;
        }
        r.push(RenderIndex {
            index,
            is_edge: f[j] == 1,
        });
        i += 1;
    }
    Some(r)
}
