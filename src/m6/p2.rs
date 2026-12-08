use super::*;

pub(super) enum T017 {
    Warp {
        canvas_grid: Vec<f32>,
        rows: usize,
        cols: usize,
    },
    Rotation {
        origin_x: f32,
        origin_y: f32,
        angle_rad: f32,
        scale: f32,
        reflect_x: bool,
        reflect_y: bool,
        parent_idx: i32,
    },
}

pub(super) fn f700(
    local_x: f32,
    local_y: f32,
    grid: &[f32],
    rows: usize,
    cols: usize,
) -> (f32, f32) {
    if cols == 0 || rows == 0 || grid.len() < 2 * (cols + 1) * (rows + 1) {
        return (local_x, local_y);
    }
    let gx = local_x * cols as f32;
    let gy = local_y * rows as f32;
    let col = (gx.floor() as i32).max(0).min(cols as i32 - 1) as usize;
    let row = (gy.floor() as i32).max(0).min(rows as i32 - 1) as usize;
    let fx = gx - col as f32;
    let fy = gy - row as f32;

    let stride = cols + 1;
    let i00 = 2 * (col + row * stride);
    let i10 = 2 * (col + 1 + row * stride);
    let i01 = 2 * (col + (row + 1) * stride);
    let i11 = 2 * (col + 1 + (row + 1) * stride);

    let w00 = (1.0 - fx) * (1.0 - fy);
    let w10 = fx * (1.0 - fy);
    let w01 = (1.0 - fx) * fy;
    let w11 = fx * fy;

    let x = grid[i00] * w00 + grid[i10] * w10 + grid[i01] * w01 + grid[i11] * w11;
    let y = grid[i00 + 1] * w00 + grid[i10 + 1] * w10 + grid[i01 + 1] * w01 + grid[i11 + 1] * w11;
    (x, y)
}

pub(super) fn f164(
    deformers: &[T017],
    mut deformer_idx: i32,
    mut local_x: f32,
    mut local_y: f32,
    ppu: f32,
    canvas_ox: f32,
    canvas_oy: f32,
) -> (f32, f32) {
    while deformer_idx >= 0 {
        match &deformers[deformer_idx as usize] {
            T017::Warp {
                canvas_grid,
                rows,
                cols,
            } => {
                return f700(local_x, local_y, canvas_grid, *rows, *cols);
            }
            T017::Rotation {
                origin_x,
                origin_y,
                angle_rad,
                scale,
                reflect_x,
                reflect_y,
                parent_idx,
            } => {
                let cos_a = angle_rad.cos();
                let sin_a = angle_rad.sin();
                let rx: f32 = if *reflect_x { -1.0 } else { 1.0 };
                let ry: f32 = if *reflect_y { -1.0 } else { 1.0 };
                (local_x, local_y) = (
                    (cos_a * scale * rx) * local_x + (-sin_a * scale * ry) * local_y + origin_x,
                    (sin_a * scale * rx) * local_x + (cos_a * scale * ry) * local_y + origin_y,
                );
                deformer_idx = *parent_idx;
            }
        }
    }
    f353(local_x, local_y, ppu, canvas_ox, canvas_oy)
}

pub(super) fn f618(
    deformers: &[T017],
    deformer_idx: i32,
    points: &[f32],
    ppu: f32,
    canvas_ox: f32,
    canvas_oy: f32,
) -> Vec<f32> {
    let n = points.len() / 2;
    let mut result = Vec::with_capacity(points.len());
    for i in 0..n {
        let (x, y) = f164(
            deformers,
            deformer_idx,
            points[i * 2],
            points[i * 2 + 1],
            ppu,
            canvas_ox,
            canvas_oy,
        );
        result.push(x);
        result.push(y);
    }
    result
}
