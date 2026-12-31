use std::time::Duration;
use taleaxis_motion::{ChainPose, Contact, FrameInput, Pose, Vec3};

#[test]
fn rejects_invalid_components_and_zero_normals() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for values in [[bad, 0., 0.], [0., bad, 0.], [0., 0., bad]] {
            assert!(Vec3::new(values).is_none());
        }
    }
    let origin = Vec3::new([0., -0., 0.]).unwrap();
    assert!(Contact::new(1, origin, origin).is_none());
}

#[test]
fn floor_to_wall_fixture_keeps_contacts_in_their_own_surface_frames() {
    let origin = Vec3::new([0.; 3]).unwrap();
    let up = Vec3::new([0., 1., 0.]).unwrap();
    let floor = Contact::new(1, origin, up).unwrap();
    let wall = Contact::new(2, origin, up).unwrap();
    let input = FrameInput {
        body_target: Vec3::new([1., 1., 0.]).unwrap(),
        candidates: &[floor, wall],
        previous_contacts: &[Some(floor), None],
        elapsed: Duration::from_millis(16),
    };

    // A hand-authored reference frame, not the result of a solver.
    let pose = Pose {
        body: input.body_target,
        chains: vec![
            ChainPose {
                joints: vec![input.body_target, up],
                contact: input.previous_contacts[0],
            },
            ChainPose {
                joints: vec![input.body_target, Vec3::new([2., 1., 0.]).unwrap()],
                contact: Some(input.candidates[1]),
            },
        ],
    };
    let [a, b] = [
        pose.chains[0].contact.unwrap(),
        pose.chains[1].contact.unwrap(),
    ];
    assert_eq!(a.local_point, b.local_point);
    assert_ne!(a.surface, b.surface);
    assert_eq!(b.local_normal().components(), [0., 1., 0.]);
}
