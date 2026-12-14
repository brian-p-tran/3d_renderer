use glam::{Mat3, Vec3, Vec2};
use crate::material::Material;
use crate::hit::LocalHit;
use crate::ray::Ray;
use crate::shape::{Shape, ShapeBase};
use crate::transform::Transform;

#[derive(Debug, Clone)]
pub struct PolyMesh {
    base: ShapeBase,
    vertices: Vec<Vec3>,
    normals: Vec<Vec3>,
    triangles: Vec<[u32; 3]>,
}

impl PolyMesh {
    pub fn new(vertices: Vec<Vec3>, triangles: Vec<[u32; 3]>, normals: Vec<Vec3>, material: Material) -> Self {
        Self::with_transform(vertices, triangles, normals, Transform::identity(), material)
    }

    pub fn with_transform(
        vertices: Vec<Vec3>,
        triangles: Vec<[u32; 3]>,
        normals: Vec<Vec3>,
        transform: Transform,
        material: Material,
    ) -> Self {
        let base = ShapeBase { transform, material };
        Self { base, vertices, normals, triangles }
    }

    //hard edges: square base at y = 0, apex at (0, height, 0).
    //every face gets its own copy of its corners so each corner can carry the flat face normal.
    pub fn pyramid(height: f32, transform: Transform, material: Material) -> Self {
        let apex = Vec3::new(0.0, height, 0.0);
        let [a, b, c, d] = [
            Vec3::new(-1.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, -1.0),
            Vec3::new(-1.0, 0.0, -1.0),
        ];
        //counter clockwise seen from outside, so (b - a) x (c - a) points out
        let faces = [[a, b, apex], [b, c, apex], [c, d, apex], [d, a, apex], [a, d, c], [a, c, b]];

        let (mut vertices, mut normals, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        for [p, q, r] in faces {
            let n = (q - p).cross(r - p).normalize();
            let i = vertices.len() as u32;
            vertices.extend([p, q, r]);
            normals.extend([n, n, n]);
            triangles.push([i, i + 1, i + 2]);
        }
        Self::with_transform(vertices, triangles, normals, transform, material)
    }

    //smooth edges: an n x n grid of shared vertices lying on the unit sphere, x and z in [-0.6, 0.6].
    //the normal at each vertex is the sphere normal, so shading interpolates across shared edges.
    pub fn smooth_patch(n: usize, transform: Transform, material: Material) -> Self {
        let mut vertices = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let x = -0.6 + 1.2 * j as f32 / (n - 1) as f32;
                let z = -0.6 + 1.2 * i as f32 / (n - 1) as f32;
                vertices.push(Vec3::new(x, (1.0 - x * x - z * z).sqrt(), z));
            }
        }
        let normals = vertices.clone(); //unit sphere: normal = position

        let mut triangles = Vec::new();
        for i in 0..n - 1 {
            for j in 0..n - 1 {
                let v00 = (i * n + j) as u32;
                let (v01, v10, v11) = (v00 + 1, v00 + n as u32, v00 + n as u32 + 1);
                triangles.push([v00, v10, v01]); //wound so the face normal points +y
                triangles.push([v01, v10, v11]);
            }
        }
        Self::with_transform(vertices, triangles, normals, transform, material)
    }

    pub fn corners(&self, t: usize) -> [Vec3; 3] { // three points of triangles
        let [i, j, k] = self.triangles[t];
        [self.vertices[i as usize], self.vertices[j as usize], self.vertices[k as usize]]
    }

    pub fn corner_normals(&self, t: usize) -> [Vec3; 3] { // three normals of triangles
        let [i, j, k] = self.triangles[t];
        [self.normals[i as usize], self.normals[j as usize], self.normals[k as usize]]
    }

    pub fn face_normal(&self, t: usize) -> Vec3 { // normal of triangle
        let [a, b, c] = self.corners(t);
        (b - a).cross(c - a).normalize() // cross product of two edges than normalize
    }

    fn hit_triangle(&self, tri: usize, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let [a, b, c] = self.corners(tri);
        let e = ray.origin();
        let d = ray.direction();
        let (c0, c1) = (a - b, a - c);
        let rhs = a - e;
        let det = Mat3::from_cols(c0, c1, d).determinant();
        if det.abs() < 1e-8 { return None; } //ray is parallel

        let t = Mat3::from_cols(c0, c1, rhs).determinant() / det;
        if t < t_min || t > t_max { return None; }
        let gamma = Mat3::from_cols(c0, rhs, d).determinant() / det;
        if gamma < 0.0 || gamma > 1.0 { return None; }
        let beta = Mat3::from_cols(rhs, c1, d).determinant() / det;
        if beta < 0.0 || beta > 1.0 - gamma { return None; }

        //p = α a + β b + γ c → n = α na + β nb + γ nc
        let alpha = 1.0 - beta - gamma;
        let [na, nb, nc] = self.corner_normals(tri);
        let n = alpha * na + beta * nb + gamma * nc;

        Some(LocalHit { t, n, uv: Vec2::ZERO })
    }
}

impl Shape for PolyMesh {
    fn base(&self) -> &ShapeBase {
        &self.base
    }

    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit> {
        let mut closest = t_max;
        let mut hit = None;
        for tri in 0..self.triangles.len() {
            if let Some(h) = self.hit_triangle(tri, ray, t_min, closest) {
                closest = h.t;
                hit = Some(h);
            }
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 1e-4;
    const H: f32 = 1.5;

    fn mat() -> Material {
        Material::new(Vec3::splat(0.5), Vec3::splat(0.5), Vec3::ZERO, 1.0)
    }

    fn pyramid() -> PolyMesh {
        PolyMesh::pyramid(H, Transform::identity(), mat())
    }

    fn patch() -> PolyMesh {
        PolyMesh::smooth_patch(4, Transform::identity(), mat())
    }

    fn down_at(x: f32, z: f32) -> Ray {
        Ray::new(Vec3::new(x, 5.0, z), Vec3::NEG_Y)
    }

    fn assert_vec_eq(got: Vec3, want: Vec3, eps: f32) {
        assert!(got.abs_diff_eq(want, eps), "expected {:?}, got {:?}", want, got);
    }

    //outward normals of the +z and +x sides
    fn front_normal() -> Vec3 { Vec3::new(0.0, 1.0, H).normalize() }
    fn right_normal() -> Vec3 { Vec3::new(H, 1.0, 0.0).normalize() }

    #[test]
    fn pyramid_has_six_outward_faces() {
        let p = pyramid();
        assert_eq!(p.triangles.len(), 6);
        for t in 0..6 {
            let [a, b, c] = p.corners(t);
            let centroid = (a + b + c) / 3.0;
            let inside = Vec3::new(0.0, 0.3, 0.0);
            assert!(p.face_normal(t).dot(centroid - inside) > 0.0, "face {} points inward", t);
        }
    }

    #[test]
    fn ray_down_hits_front_face() {
        //front face plane is y = H * (1 - z), so at z = 0.5 the surface is at y = 0.75
        let h = pyramid().hit(down_at(0.0, 0.5), 0.001, f32::INFINITY).unwrap();
        assert!((h.t - 4.25).abs() < EPS, "t = {}", h.t);
        assert_vec_eq(h.p, Vec3::new(0.0, 0.75, 0.5), EPS);
        assert_vec_eq(h.n, front_normal(), EPS);
        assert!(h.front_face);
    }

    #[test]
    fn flat_face_normal_is_constant_across_the_face() {
        let p = pyramid();
        let n1 = p.hit(down_at(0.0, 0.5), 0.001, f32::INFINITY).unwrap().n;
        let n2 = p.hit(down_at(-0.4, 0.8), 0.001, f32::INFINITY).unwrap().n;
        assert_vec_eq(n1, n2, EPS);
    }

    #[test]
    fn hard_edge_normal_jumps_between_faces() {
        //straddle the front/right edge, which runs from (1, 0, 1) to the apex along x = z
        let p = pyramid();
        let front = p.hit(down_at(0.5, 0.5 + 1e-3), 0.001, f32::INFINITY).unwrap();
        let right = p.hit(down_at(0.5 + 1e-3, 0.5), 0.001, f32::INFINITY).unwrap();
        assert_vec_eq(front.n, front_normal(), EPS);
        assert_vec_eq(right.n, right_normal(), EPS);
        assert!(front.n.dot(right.n) < 0.9, "normals should differ across a hard edge");
    }

    #[test]
    fn horizontal_ray_returns_the_closest_face() {
        //passes through both the front (z = 0.8) and back (z = -0.8) faces
        let h = pyramid().hit(Ray::new(Vec3::new(0.0, 0.3, 5.0), Vec3::NEG_Z), 0.001, f32::INFINITY).unwrap();
        assert!((h.t - 4.2).abs() < EPS, "t = {}", h.t);
        assert_vec_eq(h.n, front_normal(), EPS);
    }

    #[test]
    fn ray_up_hits_the_base() {
        let h = pyramid().hit(Ray::new(Vec3::new(0.2, -2.0, 0.3), Vec3::Y), 0.001, f32::INFINITY).unwrap();
        assert!((h.t - 2.0).abs() < EPS);
        assert_vec_eq(h.n, Vec3::NEG_Y, EPS);
        assert!(h.front_face);
    }

    #[test]
    fn ray_past_the_side_misses() {
        assert!(pyramid().hit(down_at(1.5, 0.0), 0.001, f32::INFINITY).is_none());
    }

    #[test]
    fn hit_beyond_t_max_is_rejected() {
        assert!(pyramid().hit(down_at(0.0, 0.5), 0.001, 4.0).is_none());
    }

    #[test]
    fn smooth_patch_has_connected_triangles() {
        let p = patch();
        assert_eq!(p.vertices.len(), 16);
        assert_eq!(p.triangles.len(), 18);
        for t in 0..p.triangles.len() {
            assert!(p.face_normal(t).y > 0.0, "triangle {} faces down", t);
        }
    }

    #[test]
    fn smooth_normal_at_a_vertex_is_the_vertex_normal() {
        //(0.2, _, 0.2) is an interior grid vertex shared by six triangles
        let h = patch().hit(down_at(0.2 + 1e-4, 0.2 + 1e-4), 0.001, f32::INFINITY).unwrap();
        let v = Vec3::new(0.2, (1.0f32 - 0.08).sqrt(), 0.2);
        assert_vec_eq(h.n, v, 1e-3);
    }

    #[test]
    fn smooth_normal_is_interpolated_not_flat() {
        let p = patch();
        let [a, b, c] = p.corners(4);
        let centroid = (a + b + c) / 3.0;
        let h = p.hit(down_at(centroid.x, centroid.z), 0.001, f32::INFINITY).unwrap();
        assert_vec_eq(h.p, centroid, EPS);
        //off-center triangle, so its corner normals average to something tilted away from the face normal
        assert!(!h.n.abs_diff_eq(p.face_normal(4), 1e-3), "got the flat face normal {:?}", h.n);
        assert_vec_eq(h.n, ((a + b + c) / 3.0).normalize(), EPS);
    }

    #[test]
    fn smooth_normal_is_continuous_across_a_shared_edge() {
        //x = 0.2 is a grid line, so the two rays hit triangles in different cells
        let p = patch();
        let left = p.hit(down_at(0.2 - 1e-3, 0.0), 0.001, f32::INFINITY).unwrap();
        let right = p.hit(down_at(0.2 + 1e-3, 0.0), 0.001, f32::INFINITY).unwrap();
        assert_vec_eq(left.n, right.n, 1e-2);
    }

    #[test]
    fn transformed_pyramid_moves_with_its_transform() {
        let t = Transform::new(Vec3::new(3.0, -1.0, -6.0), Vec3::ZERO, Vec3::ONE);
        let p = PolyMesh::pyramid(H, t, mat());
        let h = p.hit(Ray::new(Vec3::new(3.0, 5.0, -5.5), Vec3::NEG_Y), 0.001, f32::INFINITY).unwrap();
        assert_vec_eq(h.p, Vec3::new(3.0, -0.25, -5.5), EPS);
        assert_vec_eq(h.n, front_normal(), EPS);
    }
}
