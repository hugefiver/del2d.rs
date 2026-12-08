use super::p1::{Allocation, BuildResult};
use super::*;

pub(super) fn f663(heap: &impl Allocation, options: &T118) -> BuildResult<()> {
    heap.scope(0, move || {
        if options.canvas_width <= 0 {
            return invalid_input("canvas_width must be > 0");
        }
        if options.canvas_height <= 0 {
            return invalid_input("canvas_height must be > 0");
        }
        if options.scenes.is_empty() {
            return invalid_input("at least one CAN3 scene must be provided");
        }
        for scene in &options.scenes {
            f675(heap, scene)?;
        }
        Ok(())
    })
}
pub(super) fn f675(heap: &impl Allocation, options: &T016) -> BuildResult<()> {
    heap.scope(0, move || {
        if !options.fps.is_finite() || options.fps <= 0.0 {
            return invalid_input("fps must be finite and > 0");
        }
        if options.duration_frames <= 0 {
            return invalid_input("duration_frames must be > 0");
        }
        if options.parameter_curves.is_empty()
            && options.part_opacity_curves.is_empty()
            && options.model_opacity_curve.is_none()
            && options.model_eye_blink_curve.is_none()
            && options.model_lip_sync_curve.is_none()
            && options.user_data.is_empty()
            && options.form_animation.is_none()
        {
            return invalid_input("at least one CAN3 curve or userData entry must be provided");
        }
        let duplicate = f234(
            heap,
            options
                .parameter_curves
                .iter()
                .map(|curve| curve.parameter_id.as_str()),
        )?;
        for (index, curve) in options.parameter_curves.iter().enumerate() {
            if curve.parameter_id.trim().is_empty() {
                return invalid_input("parameter curve id must not be empty");
            }
            if duplicate == Some(index) {
                return invalid_input("parameter curve id must be unique");
            }
            f641(
                heap,
                &curve.points,
                "parameter curve",
                options.duration_frames,
            )?;
        }
        let duplicate = f234(
            heap,
            options
                .part_opacity_curves
                .iter()
                .map(|curve| curve.part_id.as_str()),
        )?;
        for (index, curve) in options.part_opacity_curves.iter().enumerate() {
            if curve.part_id.trim().is_empty() {
                return invalid_input("part opacity curve id must not be empty");
            }
            if duplicate == Some(index) {
                return invalid_input("part opacity curve id must be unique");
            }
            f684(
                heap,
                &curve.points,
                "part opacity curve",
                options.duration_frames,
            )?;
        }
        if let Some(curve) = &options.model_opacity_curve {
            f684(
                heap,
                &curve.points,
                "model opacity curve",
                options.duration_frames,
            )?;
        }
        if let Some(curve) = &options.model_eye_blink_curve {
            f684(
                heap,
                &curve.points,
                "model eye blink curve",
                options.duration_frames,
            )?;
            if curve.parameter_ids.is_empty() {
                return invalid_input("model eye blink parameter ids must not be empty");
            }
            let duplicate = f234(heap, curve.parameter_ids.iter().map(String::as_str))?;
            for (index, parameter_id) in curve.parameter_ids.iter().enumerate() {
                if parameter_id.trim().is_empty() {
                    return invalid_input("model eye blink parameter id must not be blank");
                }
                if duplicate == Some(index) {
                    return invalid_input("model eye blink parameter ids must be unique");
                }
            }
        }
        if let Some(curve) = &options.model_lip_sync_curve {
            f684(
                heap,
                &curve.points,
                "model lip sync curve",
                options.duration_frames,
            )?;
            if curve.parameter_ids.is_empty() {
                return invalid_input("model lip sync parameter ids must not be empty");
            }
            let duplicate = f234(heap, curve.parameter_ids.iter().map(String::as_str))?;
            for (index, parameter_id) in curve.parameter_ids.iter().enumerate() {
                if parameter_id.trim().is_empty() {
                    return invalid_input("model lip sync parameter id must not be blank");
                }
                if duplicate == Some(index) {
                    return invalid_input("model lip sync parameter ids must be unique");
                }
            }
        }
        if let Some(form_animation) = &options.form_animation {
            f646(heap, form_animation, options.duration_frames)?;
        }
        Ok(())
    })
}
fn f646(heap: &impl Allocation, animation: &T049, duration_frames: i32) -> BuildResult<()> {
    heap.scope(0, move || {
    if animation.tracks.is_empty() {
        return invalid_input("form animation tracks must not be empty");
    }
    let duplicate = f234(heap, animation.tracks.iter().map(|track| track.art_mesh_guid.as_str()))?;
    for (index, track) in animation.tracks.iter().enumerate() {
        if track.art_mesh_guid.trim().is_empty() {
            return invalid_input("form animation ArtMesh GUID must not be empty");
        }
        if duplicate == Some(index) {
            return invalid_input("form animation ArtMesh GUIDs must be unique");
        }
        if track.name.trim().is_empty() {
            return invalid_input("form animation track name must not be empty");
        }
        if track.original_positions.is_empty() {
            return invalid_input("form animation original positions must not be empty");
        }
        if track.original_positions.len() % 2 != 0 {
            return invalid_input("form animation original positions length must be even");
        }
        if track
            .original_positions
            .iter()
            .any(|value| !value.is_finite())
        {
            return invalid_input("form animation original positions must be finite");
        }
        f647(heap,
            track.original_visual_state,
            "form animation original visual state",
        )?;
        if track.indices.is_empty() {
            return invalid_input("form animation indices must not be empty");
        }
        let vertex_count = track.original_positions.len() / 2;
        for &index in &track.indices {
            if index < 0 {
                return invalid_input("form animation indices must be nonnegative");
            }
            if index as usize >= vertex_count {
                return invalid_input("form animation index must be within vertex count");
            }
        }
        f638(heap, track)?;
        if track.frames.is_empty() {
            return invalid_input("form animation frames must not be empty");
        }
        let mut previous = None;
        for frame in &track.frames {
            if frame.frame < 0 {
                return invalid_input("form animation frame must be nonnegative");
            }
            if frame.frame > duration_frames {
                return invalid_input("form animation frame must be within scene duration");
            }
            if previous.is_some_and(|value| frame.frame <= value) {
                return invalid_input("form animation frames must be strictly ascending");
            }
            previous = Some(frame.frame);
            if frame.positions.len() != track.original_positions.len() {
                return invalid_input(
                    "form animation target positions length must equal original positions length",
                );
            }
            if frame.positions.iter().any(|value| !value.is_finite()) {
                return invalid_input("form animation target positions must be finite");
            }
            f647(heap, frame.visual_state, "form animation target visual state")?;
        }
    }
    Ok(())
})
}

fn f647(heap: &impl Allocation, visual_state: T052, label: &str) -> BuildResult<()> {
    heap.scope(0, move || {
        if !visual_state.opacity.is_finite() || !(0.0..=1.0).contains(&visual_state.opacity) {
            return invalid_input(format!("{label} opacity must be finite and in [0, 1]"));
        }
        if visual_state
            .multiply_color
            .into_iter()
            .chain(visual_state.screen_color)
            .any(|value| !value.is_finite() || !(0.0..=1.0).contains(&value))
        {
            return invalid_input(format!("{label} colors must be finite and in [0, 1]"));
        }
        Ok(())
    })
}

fn f638(heap: &impl Allocation, track: &T051) -> BuildResult<()> {
    heap.scope(0, move || {
    let vertex_count = track.original_positions.len() / 2;
    let mut covered = heap.repeat(false, vertex_count)?;
    for &index in &track.indices {
        covered[index as usize] = true;
    }
    if covered.iter().any(|seen| !seen) {
        return invalid_input(
            "form animation indices must describe complete ArtMesh topology, not a sparse changed-vertex subset",
        );
    }
    Ok(())
})
}

fn f641(
    heap: &impl Allocation,
    points: &[T129],
    label: &str,
    duration_frames: i32,
) -> BuildResult<()> {
    heap.scope(0, move || {
        if points.is_empty() {
            return invalid_input(format!("{label} points must not be empty"));
        }
        let mut prev_frame = None;
        for point in points {
            if point.frame < 0 {
                return invalid_input(format!("{label} frame must be >= 0"));
            }
            if point.frame > duration_frames {
                return invalid_input(format!("{label} frame must be within scene duration"));
            }
            if let Some(prev) = prev_frame
                && point.frame <= prev
            {
                return invalid_input(format!("{label} frames must be strictly ascending"));
            }
            prev_frame = Some(point.frame);
            if !point.value.is_finite() {
                return invalid_input(format!("{label} value must be finite"));
            }
            if let Some(prev) = &point.prev_handle
                && (!prev.frame.is_finite() || !prev.value.is_finite())
            {
                return invalid_input(format!("{label} prev handle must be finite"));
            }
            if let Some(next) = &point.next_handle
                && (!next.frame.is_finite() || !next.value.is_finite())
            {
                return invalid_input(format!("{label} next handle must be finite"));
            }
        }
        Ok(())
    })
}

fn f684(
    heap: &impl Allocation,
    points: &[T129],
    label: &str,
    duration_frames: i32,
) -> BuildResult<()> {
    heap.scope(0, move || {
        f641(heap, points, label, duration_frames)?;
        for point in points {
            if !(0.0..=1.0).contains(&point.value) {
                return invalid_input(format!("{label} value must be in [0, 1]"));
            }
        }
        Ok(())
    })
}

pub(super) fn f234<'a>(
    heap: &impl Allocation,
    values: impl IntoIterator<Item = &'a str>,
) -> BuildResult<Option<usize>> {
    heap.scope(0, move || {
        let mut indexed = heap.collect(
            values
                .into_iter()
                .enumerate()
                .map(|(index, value)| Ok((value, index))),
        )?;
        indexed.sort_unstable();
        Ok(indexed
            .windows(2)
            .filter(|pair| pair[0].0 == pair[1].0)
            .map(|pair| pair[1].1)
            .min())
    })
}
fn invalid_input<T>(message: impl Into<String>) -> BuildResult<T> {
    Err(m0::invalid_input(message))
}
