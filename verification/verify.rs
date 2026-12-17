//! Standalone proof root for the production tessellation output routines.
#![feature(proc_macro_hygiene)]
#[path = "../src/tess/indices.rs"]
mod indices;

use indices::*;
use vstd::prelude::*;
verus! {
// Caller checks bind the contracts to the GLU indexing convention.
fn render_contract(elements:&[u32], flags:&[u8], clients:&[u32], n:usize, triangle:usize, k:usize)
    requires valid(elements@,flags@,clients@,n as int), 3*triangle+2<elements.len(), k<3
{
    let indices=render(elements,flags,clients,n);
    assert(indices.is_some());
    let ghost result=indices.unwrap()@;
    let ghost i=3*triangle+k;
    let ghost j=elements.len()-3-3*triangle+k;
    assert(result.len()==elements.len());
    assert(result[i].index==clients@[elements@[j] as int]);
    assert(result[i].index<n);
    assert(result[i].is_edge==(flags@[j]==1));
}

fn connected_corner(vertex:u32,neighbor:u32){
    let mut row=[u32::MAX;8];
    let mut flags=[0u8;4];
    corner(&mut row,&mut flags,2,vertex,neighbor);
    assert(row[2]==vertex && row[6]==neighbor);
    assert((flags[2]==1)==(neighbor==u32::MAX));
    assert(row[3]==u32::MAX && row[7]==u32::MAX && flags[3]==0);
}
}
