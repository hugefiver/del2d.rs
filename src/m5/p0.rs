use super::p1::{Allocation, BuildResult};
use super::*;

impl T135 for T010 {
    fn payload(&self) -> usize {
        0
    }
}
impl T135 for T129 {
    fn payload(&self) -> usize {
        self.prev_handle.payload() + self.next_handle.payload()
    }
}
impl T135 for T128 {
    fn payload(&self) -> usize {
        self.parameter_id.payload()
            + self.parameter_guid.payload()
            + self.parameter_display_name.payload()
            + self.points.payload()
    }
}
impl T135 for T134 {
    fn payload(&self) -> usize {
        self.part_id.payload()
            + self.part_guid.payload()
            + self.part_display_name.payload()
            + self.points.payload()
    }
}
impl T135 for T084 {
    fn payload(&self) -> usize {
        self.points.payload()
    }
}
impl T135 for T085 {
    fn payload(&self) -> usize {
        self.points.payload() + self.parameter_ids.payload()
    }
}
impl T135 for T111 {
    fn payload(&self) -> usize {
        self.value.payload()
    }
}
impl T135 for T049 {
    fn payload(&self) -> usize {
        self.tracks.payload()
    }
}
impl T135 for T051 {
    fn payload(&self) -> usize {
        self.art_mesh_guid.payload()
            + self.name.payload()
            + self.indices.payload()
            + self.original_positions.payload()
            + self.frames.payload()
    }
}
impl T135 for T050 {
    fn payload(&self) -> usize {
        self.positions.payload()
    }
}
impl T135 for T075 {
    fn payload(&self) -> usize {
        self.cmo3_path.payload()
            + self.output_path.payload()
            + self.parameter_curves.payload()
            + self.part_opacity_curves.payload()
            + self.model_opacity_curve.payload()
            + self.model_eye_blink_curve.payload()
            + self.model_lip_sync_curve.payload()
            + self.user_data.payload()
            + self.form_animation.payload()
            + self.animation_name.payload()
            + self.scene_name.payload()
            + self.parameter_group_guid.payload()
    }
}
impl T135 for T016 {
    fn payload(&self) -> usize {
        self.scene_name.payload()
            + self.parameter_curves.payload()
            + self.part_opacity_curves.payload()
            + self.model_opacity_curve.payload()
            + self.model_eye_blink_curve.payload()
            + self.model_lip_sync_curve.payload()
            + self.user_data.payload()
            + self.form_animation.payload()
            + self.parameter_group_guid.payload()
    }
}
impl T135 for T118 {
    fn payload(&self) -> usize {
        self.cmo3_path.payload()
            + self.output_path.payload()
            + self.animation_name.payload()
            + self.scenes.payload()
            + self.parameter_group_guid.payload()
    }
}
fn f115(heap: &impl Allocation, value: &T010) -> BuildResult<T010> {
    heap.scope(0, move || {
        Ok(T010 {
            frame: value.frame,
            value: value.value,
        })
    })
}
fn f123(heap: &impl Allocation, value: &T129) -> BuildResult<T129> {
    heap.scope(0, move || {
        Ok(T129 {
            frame: value.frame,
            value: value.value,
            curve_type: value.curve_type,
            prev_handle: value
                .prev_handle
                .as_ref()
                .map(|value| f115(heap, value))
                .transpose()?,
            next_handle: value
                .next_handle
                .as_ref()
                .map(|value| f115(heap, value))
                .transpose()?,
        })
    })
}
fn f122(heap: &impl Allocation, value: &T128) -> BuildResult<T128> {
    heap.scope(0, move || {
        Ok(T128 {
            parameter_id: heap.string(&value.parameter_id)?,
            parameter_guid: value
                .parameter_guid
                .as_ref()
                .map(|value| heap.string(value))
                .transpose()?,
            parameter_display_name: value
                .parameter_display_name
                .as_ref()
                .map(|value| heap.string(value))
                .transpose()?,
            fade_in_msec: value.fade_in_msec,
            fade_out_msec: value.fade_out_msec,
            points: heap.collect(value.points.iter().map(|value| f123(heap, value)))?,
        })
    })
}
fn f124(heap: &impl Allocation, value: &T134) -> BuildResult<T134> {
    heap.scope(0, move || {
        Ok(T134 {
            part_id: heap.string(&value.part_id)?,
            part_guid: value
                .part_guid
                .as_ref()
                .map(|value| heap.string(value))
                .transpose()?,
            part_display_name: value
                .part_display_name
                .as_ref()
                .map(|value| heap.string(value))
                .transpose()?,
            points: heap.collect(value.points.iter().map(|value| f123(heap, value)))?,
        })
    })
}
fn f119(heap: &impl Allocation, value: &T084) -> BuildResult<T084> {
    heap.scope(0, move || {
        Ok(T084 {
            points: heap.collect(value.points.iter().map(|value| f123(heap, value)))?,
        })
    })
}
fn f120(heap: &impl Allocation, value: &T085) -> BuildResult<T085> {
    heap.scope(0, move || {
        Ok(T085 {
            points: heap.collect(value.points.iter().map(|value| f123(heap, value)))?,
            parameter_ids: heap
                .collect(value.parameter_ids.iter().map(|value| heap.string(value)))?,
        })
    })
}
fn f121(heap: &impl Allocation, value: &T111) -> BuildResult<T111> {
    heap.scope(0, move || {
        Ok(T111 {
            frame: value.frame,
            value: heap.string(&value.value)?,
        })
    })
}
fn f116(heap: &impl Allocation, value: &T049) -> BuildResult<T049> {
    heap.scope(0, move || {
        Ok(T049 {
            tracks: heap.collect(value.tracks.iter().map(|value| f118(heap, value)))?,
        })
    })
}
fn f118(heap: &impl Allocation, value: &T051) -> BuildResult<T051> {
    heap.scope(0, move || {
        Ok(T051 {
            art_mesh_guid: heap.string(&value.art_mesh_guid)?,
            name: heap.string(&value.name)?,
            indices: heap.copy(&value.indices)?,
            original_positions: heap.copy(&value.original_positions)?,
            original_visual_state: value.original_visual_state,
            frames: heap.collect(value.frames.iter().map(|value| f117(heap, value)))?,
        })
    })
}
fn f117(heap: &impl Allocation, value: &T050) -> BuildResult<T050> {
    heap.scope(0, move || {
        Ok(T050 {
            frame: value.frame,
            positions: heap.copy(&value.positions)?,
            visual_state: value.visual_state,
        })
    })
}
pub(super) fn f561(heap: &impl Allocation, value: &T075) -> BuildResult<T016> {
    heap.scope(0, move || {
        Ok(T016 {
            scene_name: heap.string(&value.scene_name)?,
            fps: value.fps,
            duration_frames: value.duration_frames,
            is_loop_motion: value.is_loop_motion,
            parameter_curves: heap
                .collect(value.parameter_curves.iter().map(|value| f122(heap, value)))?,
            part_opacity_curves: heap.collect(
                value
                    .part_opacity_curves
                    .iter()
                    .map(|value| f124(heap, value)),
            )?,
            model_opacity_curve: value
                .model_opacity_curve
                .as_ref()
                .map(|value| f119(heap, value))
                .transpose()?,
            model_eye_blink_curve: value
                .model_eye_blink_curve
                .as_ref()
                .map(|value| f120(heap, value))
                .transpose()?,
            model_lip_sync_curve: value
                .model_lip_sync_curve
                .as_ref()
                .map(|value| f120(heap, value))
                .transpose()?,
            user_data: heap.collect(value.user_data.iter().map(|value| f121(heap, value)))?,
            form_animation: value
                .form_animation
                .as_ref()
                .map(|value| f116(heap, value))
                .transpose()?,
            parameter_group_guid: value
                .parameter_group_guid
                .as_ref()
                .map(|value| heap.string(value))
                .transpose()?,
        })
    })
}
pub(super) fn f378(heap: &impl Allocation, value: &T075) -> BuildResult<T118> {
    heap.scope(0, move || {
        Ok(T118 {
            cmo3_path: heap.path(&value.cmo3_path, 0)?,
            output_path: heap.path(&value.output_path, 0)?,
            canvas_width: value.canvas_width,
            canvas_height: value.canvas_height,
            target_version: value.target_version,
            animation_name: heap.string(&value.animation_name)?,
            scenes: heap.array([f561(heap, value)?])?,
            parameter_group_guid: value
                .parameter_group_guid
                .as_ref()
                .map(|value| heap.string(value))
                .transpose()?,
        })
    })
}
