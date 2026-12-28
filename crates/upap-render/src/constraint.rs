use crate::model::{HeadRig, NodePose};
use crate::spring::{globals_from_locals, rest_locals};
use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RollAxis {
    X,
    Y,
    Z,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AimAxis {
    PositiveX,
    NegativeX,
    PositiveY,
    NegativeY,
    PositiveZ,
    NegativeZ,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConstraintKind {
    Roll { roll_axis: RollAxis },
    Aim { aim_axis: AimAxis },
    Rotation,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeConstraint {
    pub destination: usize,
    pub source: usize,
    pub weight: f32,
    pub kind: ConstraintKind,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConstraintRig {
    pub declared: bool,
    pub vrm1: bool,
    pub constraints: Vec<NodeConstraint>,
}

pub fn constraint_rig(document: &gltf::Document) -> ConstraintRig {
    let Some(extensions) = document.extensions() else {
        return ConstraintRig::default();
    };
    if extensions.get("VRMC_vrm").is_none() {
        return ConstraintRig::default();
    }
    let mut rig = ConstraintRig {
        vrm1: true,
        ..ConstraintRig::default()
    };
    let node_count = document.nodes().len();
    for node in document.nodes() {
        let Some(extension) = node
            .extensions()
            .and_then(|items| items.get("VRMC_node_constraint"))
        else {
            continue;
        };
        if let Some(constraint) = parse_constraint(node.index(), extension, node_count) {
            rig.declared = true;
            rig.constraints.push(constraint);
        }
    }
    rig
}

pub fn apply_constraints(nodes: &[NodePose], locals: &mut [Mat4], rig: &ConstraintRig) {
    if rig.constraints.is_empty() {
        return;
    }
    let order = constraint_order(nodes, rig);
    for index in order {
        let Some(constraint) = rig.constraints.get(index) else {
            continue;
        };
        apply_one(nodes, locals, constraint);
    }
}

pub fn posed_locals(
    nodes: &[NodePose],
    head: &HeadRig,
    angles: [f32; 3],
    constraints: &ConstraintRig,
) -> Vec<Mat4> {
    let mut locals = rest_locals(nodes, head, angles);
    apply_constraints(nodes, &mut locals, constraints);
    locals
}

fn parse_constraint(
    destination: usize,
    extension: &Value,
    node_count: usize,
) -> Option<NodeConstraint> {
    let constraint = extension.get("constraint")?;
    if let Some(rotation) = constraint.get("rotation") {
        return parse_common(destination, rotation, node_count, ConstraintKind::Rotation);
    }
    if let Some(roll) = constraint.get("roll") {
        let roll_axis = parse_roll_axis(roll.get("rollAxis")?.as_str()?)?;
        return parse_common(
            destination,
            roll,
            node_count,
            ConstraintKind::Roll { roll_axis },
        );
    }
    if let Some(aim) = constraint.get("aim") {
        let aim_axis = parse_aim_axis(aim.get("aimAxis")?.as_str()?)?;
        return parse_common(
            destination,
            aim,
            node_count,
            ConstraintKind::Aim { aim_axis },
        );
    }
    None
}

fn parse_common(
    destination: usize,
    value: &Value,
    node_count: usize,
    kind: ConstraintKind,
) -> Option<NodeConstraint> {
    let source = value.get("source")?.as_u64()? as usize;
    if source == destination || source >= node_count || destination >= node_count {
        return None;
    }
    let weight = value.get("weight").and_then(Value::as_f64).unwrap_or(1.0) as f32;
    Some(NodeConstraint {
        destination,
        source,
        weight: weight.clamp(0.0, 1.0),
        kind,
    })
}

fn parse_roll_axis(value: &str) -> Option<RollAxis> {
    match value {
        "X" => Some(RollAxis::X),
        "Y" => Some(RollAxis::Y),
        "Z" => Some(RollAxis::Z),
        _ => None,
    }
}

fn parse_aim_axis(value: &str) -> Option<AimAxis> {
    match value {
        "PositiveX" => Some(AimAxis::PositiveX),
        "NegativeX" => Some(AimAxis::NegativeX),
        "PositiveY" => Some(AimAxis::PositiveY),
        "NegativeY" => Some(AimAxis::NegativeY),
        "PositiveZ" => Some(AimAxis::PositiveZ),
        "NegativeZ" => Some(AimAxis::NegativeZ),
        _ => None,
    }
}

fn constraint_order(nodes: &[NodePose], rig: &ConstraintRig) -> Vec<usize> {
    let mut by_destination = vec![None; nodes.len()];
    for (index, constraint) in rig.constraints.iter().enumerate() {
        if let Some(slot) = by_destination.get_mut(constraint.destination) {
            *slot = Some(index);
        }
    }
    let mut order = Vec::new();
    let mut pending = vec![false; rig.constraints.len()];
    let mut done = vec![false; rig.constraints.len()];
    for index in 0..rig.constraints.len() {
        visit_constraint(
            index,
            nodes,
            rig,
            &by_destination,
            &mut pending,
            &mut done,
            &mut order,
        );
    }
    order
}

fn visit_constraint(
    index: usize,
    nodes: &[NodePose],
    rig: &ConstraintRig,
    by_destination: &[Option<usize>],
    pending: &mut [bool],
    done: &mut [bool],
    order: &mut Vec<usize>,
) {
    if done.get(index).copied().unwrap_or(true) {
        return;
    }
    if pending.get(index).copied().unwrap_or(false) {
        return;
    }
    if let Some(slot) = pending.get_mut(index) {
        *slot = true;
    }
    if let Some(constraint) = rig.constraints.get(index) {
        if let Some(source_constraint) = by_destination.get(constraint.source).copied().flatten() {
            visit_constraint(
                source_constraint,
                nodes,
                rig,
                by_destination,
                pending,
                done,
                order,
            );
        }
        let mut ancestor = nodes
            .get(constraint.destination)
            .and_then(|node| node.parent);
        while let Some(parent) = ancestor {
            if let Some(parent_constraint) = by_destination.get(parent).copied().flatten() {
                visit_constraint(
                    parent_constraint,
                    nodes,
                    rig,
                    by_destination,
                    pending,
                    done,
                    order,
                );
            }
            ancestor = nodes.get(parent).and_then(|node| node.parent);
        }
        let mut source_ancestor = nodes.get(constraint.source).and_then(|node| node.parent);
        while let Some(parent) = source_ancestor {
            if let Some(parent_constraint) = by_destination.get(parent).copied().flatten() {
                visit_constraint(
                    parent_constraint,
                    nodes,
                    rig,
                    by_destination,
                    pending,
                    done,
                    order,
                );
            }
            source_ancestor = nodes.get(parent).and_then(|node| node.parent);
        }
    }
    if let Some(slot) = pending.get_mut(index) {
        *slot = false;
    }
    if let Some(slot) = done.get_mut(index) {
        *slot = true;
    }
    order.push(index);
}

fn apply_one(nodes: &[NodePose], locals: &mut [Mat4], constraint: &NodeConstraint) {
    let Some(destination) = nodes.get(constraint.destination) else {
        return;
    };
    let Some(source) = nodes.get(constraint.source) else {
        return;
    };
    let dst_rest = local_rotation(destination.local);
    let src_rest = local_rotation(source.local);
    let src_current = locals
        .get(constraint.source)
        .copied()
        .map(local_rotation)
        .unwrap_or(src_rest);
    let target = match constraint.kind {
        ConstraintKind::Rotation => rotation_target(dst_rest, src_rest, src_current),
        ConstraintKind::Roll { roll_axis } => {
            roll_target(dst_rest, src_rest, src_current, roll_axis)
        }
        ConstraintKind::Aim { aim_axis } => {
            let globals = globals_from_locals(nodes, locals);
            aim_target(
                nodes,
                &globals,
                constraint.destination,
                constraint.source,
                dst_rest,
                aim_axis,
            )
        }
    };
    let posed = dst_rest.slerp(target, constraint.weight);
    if let Some(local) = locals.get_mut(constraint.destination) {
        *local = set_local_rotation(*local, posed);
    }
}

fn rotation_target(dst_rest: Quat, src_rest: Quat, src_current: Quat) -> Quat {
    let src_delta = src_rest.inverse() * src_current;
    dst_rest * src_delta
}

fn roll_target(dst_rest: Quat, src_rest: Quat, src_current: Quat, roll_axis: RollAxis) -> Quat {
    let axis = roll_axis_vec(roll_axis);
    let delta_src = src_rest.inverse() * src_current;
    let delta_src_in_parent = src_rest * delta_src * src_rest.inverse();
    let delta_src_in_dst = dst_rest.inverse() * delta_src_in_parent * dst_rest;
    let to_vec = delta_src_in_dst * axis;
    let from_to = from_to_rotation(axis, to_vec);
    dst_rest * from_to.inverse() * delta_src_in_dst
}

fn aim_target(
    nodes: &[NodePose],
    globals: &[Mat4],
    destination: usize,
    source: usize,
    dst_rest: Quat,
    aim_axis: AimAxis,
) -> Quat {
    let parent_world = parent_world_rotation(nodes, globals, destination);
    let from_vec = (parent_world * dst_rest) * aim_axis_vec(aim_axis);
    let dst_pos = world_origin(globals, destination);
    let src_pos = world_origin(globals, source);
    let to_vec = (src_pos - dst_pos).normalize_or_zero();
    if to_vec.length_squared() < 1e-8 {
        return dst_rest;
    }
    let from_to = from_to_rotation(from_vec, to_vec);
    parent_world.inverse() * from_to * parent_world * dst_rest
}

fn roll_axis_vec(axis: RollAxis) -> Vec3 {
    match axis {
        RollAxis::X => Vec3::X,
        RollAxis::Y => Vec3::Y,
        RollAxis::Z => Vec3::Z,
    }
}

fn aim_axis_vec(axis: AimAxis) -> Vec3 {
    match axis {
        AimAxis::PositiveX => Vec3::X,
        AimAxis::NegativeX => Vec3::NEG_X,
        AimAxis::PositiveY => Vec3::Y,
        AimAxis::NegativeY => Vec3::NEG_Y,
        AimAxis::PositiveZ => Vec3::Z,
        AimAxis::NegativeZ => Vec3::NEG_Z,
    }
}

fn from_to_rotation(from: Vec3, to: Vec3) -> Quat {
    let from = from.normalize_or_zero();
    let to = to.normalize_or_zero();
    if from.length_squared() < 1e-8 || to.length_squared() < 1e-8 {
        return Quat::IDENTITY;
    }
    Quat::from_rotation_arc(from, to)
}

fn local_rotation(local: Mat4) -> Quat {
    let (_, rotation, _) = local.to_scale_rotation_translation();
    rotation
}

fn set_local_rotation(local: Mat4, rotation: Quat) -> Mat4 {
    let (scale, _, translation) = local.to_scale_rotation_translation();
    Mat4::from_scale_rotation_translation(scale, rotation, translation)
}

fn parent_world_rotation(nodes: &[NodePose], globals: &[Mat4], index: usize) -> Quat {
    nodes
        .get(index)
        .and_then(|node| node.parent)
        .and_then(|parent| globals.get(parent).copied())
        .map(local_rotation)
        .unwrap_or(Quat::IDENTITY)
}

fn world_origin(globals: &[Mat4], index: usize) -> Vec3 {
    globals
        .get(index)
        .copied()
        .unwrap_or(Mat4::IDENTITY)
        .transform_point3(Vec3::ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_constraint_copies_source_delta() {
        let dst_rest = Quat::IDENTITY;
        let src_rest = Quat::IDENTITY;
        let src_current = Quat::from_rotation_y(0.4);
        let target = rotation_target(dst_rest, src_rest, src_current);
        let posed = dst_rest.slerp(target, 1.0);
        assert!((posed.y - src_current.y).abs() < 1e-5);
        assert!((posed.w - src_current.w).abs() < 1e-5);
    }

    #[test]
    fn roll_constraint_keeps_twist_around_axis() {
        let dst_rest = Quat::IDENTITY;
        let src_rest = Quat::IDENTITY;
        let src_current = Quat::from_rotation_z(0.5);
        let target = roll_target(dst_rest, src_rest, src_current, RollAxis::Z);
        assert!((target.z - src_current.z).abs() < 1e-4);
        assert!((target.w - src_current.w).abs() < 1e-4);
    }
}
