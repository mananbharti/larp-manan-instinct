//! The recycled draw-state lifecycle end to end: a list is detached after
//! its submission, its state is cleared and parked in `SPARE_STATES`
//! ([`recycle`]), the next [`spare_state`] hands it to another list, and
//! its first [`State::reset`] skips the redundant clear while the reset
//! after a recording always runs it. Drives the real `detach` / `recycle`
//! / `spare_state` path, where `State`'s own tests drive only its methods.

use super::*;
use crate::host::pix_test_support::mock_host_list;

fn test_list(host: crate::host::HostList, pipeline: usize, uploads: &[(u64, u64)]) -> Box<List> {
    let mut state = crate::draw::State::default();
    state.set_pipeline(pipeline as crate::object::This);
    for &(at, len) in uploads {
        state.upload_block(at, len);
    }
    Box::new(List {
        object: Object::new(&NEWER_LIST_FUNCTIONS),
        kind: 0,
        put: [0; 5],
        reserved: [0; 64],
        graphics_root_headers: [0; 128],
        compute_root_headers: [0; 128],
        pipeline_shadow: [0; 8],
        newer: [0; 256],
        uploads: Default::default(),
        host: Some(host),
        state: std::sync::Mutex::new(state),
        earlier: Vec::new(),
        gate: Vec::new(),
        taken: std::sync::atomic::AtomicBool::new(false),
        worked: std::sync::atomic::AtomicBool::new(false),
        syncs: std::sync::atomic::AtomicU32::new(0),
        open_events: std::sync::Mutex::new(OpenEvents::default()),
    })
}

#[test]
fn detached_recycled_state_skips_one_clear_only() {
    // No leftovers of another test in the pools this drives.
    SPARE_STATES.lock().unwrap_or_else(|e| e.into_inner()).clear();
    IDLE.lock().unwrap_or_else(|e| e.into_inner()).0.clear();
    // An idle host list, for `detach`'s spare to hand the title's list.
    let (idle_host, _idle_log) = mock_host_list();
    IDLE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .0
        .push(Idle(idle_host, 0));

    // A list whose submission recorded a pipeline and an upload block.
    let (host, _log) = mock_host_list();
    let mut list = test_list(host, 0x1234, &[(0x1000, 64)]);
    let this: This = std::ptr::from_mut::<List>(&mut *list).cast();

    // The submission is detached: the recorded state leaves with it.
    let (detached, order) = detach(&[this]);
    assert_eq!(order, [0]);
    assert_eq!(detached.len(), 1);
    let Detached {
        host,
        _uploads,
        _state: Some(recorded),
    } = detached.into_iter().next().unwrap()
    else {
        panic!("the detached list keeps its draw state");
    };
    assert_eq!(recorded.test_carry(), (0x1234, 1, false));

    // The submission has run: the state is cleared and parked clean.
    recycle(
        vec![Detached {
            host,
            _uploads: Vec::new(),
            _state: Some(recorded),
        }],
        &[],
    );
    let mut reused = spare_state();
    assert_eq!(reused.test_carry(), (0, 0, true));

    // Reused untouched: its first reset skips the redundant clear, and the
    // skip is spent at once.
    reused.reset(0x5678 as crate::object::This);
    assert_eq!(reused.test_carry(), (0x5678, 0, false));

    // A recording after it, then the next reset: a full clear runs, so
    // nothing of the recording reaches the list after.
    reused.upload_block(0x2000, 128);
    assert_eq!(reused.test_carry().1, 1);
    reused.reset(std::ptr::null());
    assert_eq!(reused.test_carry(), (0, 0, false));

    // A state parked clean and then used through a second-run entry
    // (`tables_done`, as a list run twice without a reset) is not mistaken
    // for an untouched one: the next reset clears it.
    reused.clear_for_recycle();
    assert_eq!(reused.test_carry(), (0, 0, true));
    reused.tables_done();
    reused.upload_block(0x3000, 64);
    reused.reset(std::ptr::null());
    assert_eq!(reused.test_carry(), (0, 0, false));
}
