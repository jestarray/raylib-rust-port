use crate::types::{Color, Vector3};
use crate::rlgl::{self, RL_LINES, RL_QUADS};

pub fn draw_cube(position: Vector3, width: f32, height: f32, length: f32, color: Color) {
    let x = position.x;
    let y = position.y;
    let z = position.z;

    unsafe {
        rlgl::rlSetTexture(rlgl::RLGL.State.defaultTextureId);
        rlgl::rlBegin(RL_QUADS);
        rlgl::rlColor4ub(color.r, color.g, color.b, color.a);

        // Front Face
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z + length/2.0);

        // Back Face
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z - length/2.0);

        // Top Face
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z - length/2.0);

        // Bottom Face
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z + length/2.0);

        // Right face
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z + length/2.0);

        // Left face
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlEnd();
    }
}

pub fn draw_cube_wires(position: Vector3, width: f32, height: f32, length: f32, color: Color) {
    let x = position.x;
    let y = position.y;
    let z = position.z;

    unsafe {
        rlgl::rlSetTexture(rlgl::RLGL.State.defaultTextureId);
        rlgl::rlBegin(RL_LINES);
        rlgl::rlColor4ub(color.r, color.g, color.b, color.a);

        // Front Face
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z + length/2.0);

        // Back Face
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z - length/2.0);

        // Top Face
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y + height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y + height/2.0, z + length/2.0);

        // Bottom Face
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z - length/2.0);
        rlgl::rlVertex3f(x - width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlVertex3f(x + width/2.0, y - height/2.0, z + length/2.0);
        rlgl::rlEnd();
    }
}

/// Draws a plane centered at `position`, always created on the XZ ground plane.
pub fn draw_plane(position: Vector3, size: crate::types::Vector2, color: Color) {
    unsafe {
        rlgl::rlPushMatrix();
        rlgl::rlTranslatef(position.x, position.y, position.z);
        rlgl::rlScalef(size.x, 1.0, size.y);

        draw_cube(Vector3::ZERO, 1.0, 1.0, 1.0, color);

        rlgl::rlPopMatrix();
    }
}

/// Draws a cube using a size vector.
pub fn draw_cube_v(position: Vector3, size: Vector3, color: Color) {
    draw_cube(position, size.x, size.y, size.z, color);
}

/// Draws a cube's wireframe using a size vector.
pub fn draw_cube_wires_v(position: Vector3, size: Vector3, color: Color) {
    draw_cube_wires(position, size.x, size.y, size.z, color);
}

/// Draws a line between two 3D points.
pub fn draw_line_3d(start_pos: Vector3, end_pos: Vector3, color: Color) {
    unsafe {
        rlgl::rlBegin(RL_LINES);
        rlgl::rlColor4ub(color.r, color.g, color.b, color.a);
        rlgl::rlVertex3f(start_pos.x, start_pos.y, start_pos.z);
        rlgl::rlVertex3f(end_pos.x, end_pos.y, end_pos.z);
        rlgl::rlEnd();
    }
}

pub fn draw_grid(slices: i32, spacing: f32) {
    let half_slices = slices / 2;

    unsafe {
        rlgl::rlBegin(RL_LINES);
        rlgl::rlColor4ub(128, 128, 128, 255);

        for i in -half_slices..=half_slices {
            rlgl::rlVertex3f(i as f32 * spacing, 0.0, -half_slices as f32 * spacing);
            rlgl::rlVertex3f(i as f32 * spacing, 0.0, half_slices as f32 * spacing);

            rlgl::rlVertex3f(-half_slices as f32 * spacing, 0.0, i as f32 * spacing);
            rlgl::rlVertex3f(half_slices as f32 * spacing, 0.0, i as f32 * spacing);
        }
        rlgl::rlEnd();
    }
}
