//! Mesh processing: canonical mesh, importers, tangent space, BVH, topology, primitives.

mod alembic;
pub mod bvh;
pub mod camera;
pub mod ray_batch;
pub mod import;
pub mod mesh;
pub mod primitives;
pub mod regroup;
pub mod serialize;
pub mod spp;
pub mod tangent;
pub mod topology;
pub mod transfer;
pub mod unwrap;
pub mod uv_raster;
#[cfg(not(target_arch = "wasm32"))]
mod usd_import;
mod ply_stl;

pub use bvh::{Bvh, ClosestPoint, FlatBvh, RayHit};
pub use import::{ImportError, ImportReport, SUPPORTED_EXTENSIONS, import_mesh, import_mesh_for_baking};
#[cfg(not(target_arch = "wasm32"))]
pub use import::import_fbx_bytes;
pub use mesh::{Aabb, BuildError, Corner, MaterialSlot, Mesh, MeshBuilder, MeshObject, Submesh, SurfacePoint};
