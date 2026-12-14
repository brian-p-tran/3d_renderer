use glam::Vec3;
use crate::material::Material;
use crate::polymesh::PolyMesh;
use crate::transform::Transform;
use std::collections::HashMap;

//minimal obj loader v, vn, triangle f
pub fn load_obj(text: &str, transform: Transform, material: Material) -> PolyMesh {
    let mut positions = Vec::new(); // v lines
    let mut file_normals = Vec::new(); // vn lines
    
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    let mut normals = Vec::new();
    let mut seen: HashMap<(u32, u32), u32> = HashMap::new();

    for line in text.lines() {
        let mut w = line.split_whitespace();
        match w.next() {
            Some("v") => {
                let p: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
                positions.push(Vec3::new(p[0], p[1], p[2]));
            }
            Some("vn") => {
                let n: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
                file_normals.push(Vec3::new(n[0], n[1], n[2]).normalize());
            }
            Some("f") => {
                //Corners v, n pair
                let corners: Vec<(u32, u32)> = w.map(|s| {
                    let mut parts = s.split('/');
                    let v = parts.next().unwrap().parse::<u32>().unwrap() - 1; // 1-based -> 0-based
                    let vn = parts.nth(1).unwrap().parse::<u32>().unwrap() - 1; // 1-based -> 0-based
                    (v, vn)
                }).collect();

                //smooth shading use same vertex if (v ,vn) has been seen before
                let mut idx: Vec<u32> = Vec::new();
                for &(v, vn) in &corners {
                    if seen.contains_key(&(v, vn)) {
                        //use same vertex index
                        idx.push(seen[&(v, vn)]);
                    } else {
                        vertices.push(positions[v as usize]);
                        normals.push(file_normals[vn as usize]);
                        let new_index = vertices.len() - 1;
                        seen.insert((v, vn), new_index.try_into().unwrap());
                        idx.push(new_index.try_into().unwrap());
                    }
                }
                for i in 1..idx.len() - 1 { // fan: polygon -> triangles
                    triangles.push([idx[0], idx[i], idx[i + 1]]);
                }
            }
            _ => {} // vt, vn, #, g, usemtl ... ignored for now
        }
    }
    PolyMesh::with_transform(vertices, triangles, normals, transform, material)
}
