use crate::prelude::*;

pub fn shape_mesh<S: Into<Mesh> + Clone + Send + Sync + 'static>(
    shape: S,
) -> impl Template<Output = Mesh2d> + Send + Sync + 'static {
    template(move |ctx| {
        let handle = ctx.resource_mut::<Assets<Mesh>>().add(shape.clone());
        Ok(Mesh2d(handle))
    })
}

pub fn color_mesh_material<S: Into<ColorMaterial> + Clone + Send + Sync + 'static>(
    color: S,
) -> impl Template<Output = MeshMaterial2d<ColorMaterial>> + Send + Sync + 'static {
    template(move |ctx| {
        let handle = ctx
            .resource_mut::<Assets<ColorMaterial>>()
            .add(color.clone());
        Ok(MeshMaterial2d(handle))
    })
}
