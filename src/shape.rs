use crate::hit::{Hit, LocalHit};
use crate::material::Material;
use crate::ray::Ray;
use crate::transform::Transform;

#[derive(Copy, Clone, Debug)]
pub struct ShapeBase {
    pub transform: Transform,
    pub material: Material,
}

pub trait Shape {
    fn base(&self) -> &ShapeBase;

    //intersect a ray that is already in this shape's object space
    fn local_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<LocalHit>;

    //world ray in, world Hit out. shapes only implement local_hit.
    //direction is not normalized after transforming, so t is the same in object and world space.
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let base = self.base();
        let local_ray = base.transform.ray_to_object(ray);
        let local = self.local_hit(&local_ray, t_min, t_max)?;

        let n = base.transform.normal_to_world(local.n);
        let front_face = ray.direction().dot(n) < 0.0;
        Some(Hit {
            t: local.t,
            p: ray.eval(local.t),
            n: if front_face { n } else { -n },
            uv: local.uv,
            front_face,
            material: base.material,
        })
    }
}
