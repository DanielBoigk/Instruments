//! Opt-in: the client against ODDSound's real libMTS, with a master registered in the same
//! process. Run with `scripts/test-libmts.sh` (downloads the library); `MTS_ESP_LIBMTS` names it.

#![allow(unsafe_code)]

use std::path::PathBuf;
use std::sync::Arc;

use instruments_tuning::{LibMts, MtsClient};
use libloading::Library;

#[test]
#[ignore = "needs ODDSound's libMTS: scripts/test-libmts.sh"]
fn client_reads_a_masters_table_filter_and_scale_name() {
    let path = PathBuf::from(std::env::var_os("MTS_ESP_LIBMTS").expect("MTS_ESP_LIBMTS"));
    let client = MtsClient::with_library(Some(Arc::new(LibMts::open(&path).unwrap())));
    assert!(client.is_loaded());
    assert!(!client.has_master());

    // SAFETY: the master functions of `libMTSMaster.cpp` with their signatures; dlopen of the
    // same path returns the library the client already holds.
    unsafe {
        let master = Library::new(&path).unwrap();
        let register = *master
            .get::<unsafe extern "C" fn(*mut std::ffi::c_void)>(b"MTS_RegisterMaster\0")
            .unwrap();
        let deregister = *master
            .get::<unsafe extern "C" fn()>(b"MTS_DeregisterMaster\0")
            .unwrap();
        let set_tunings = *master
            .get::<unsafe extern "C" fn(*const f64)>(b"MTS_SetNoteTunings\0")
            .unwrap();
        let set_tuning = *master
            .get::<unsafe extern "C" fn(f64, std::ffi::c_char)>(b"MTS_SetNoteTuning\0")
            .unwrap();
        let set_name = *master
            .get::<unsafe extern "C" fn(*const std::ffi::c_char)>(b"MTS_SetScaleName\0")
            .unwrap();
        let filter = *master
            .get::<unsafe extern "C" fn(bool, std::ffi::c_char, i8)>(b"MTS_FilterNote\0")
            .unwrap();

        register(std::ptr::null_mut());
        assert!(client.has_master());
        let table: [f64; 128] = std::array::from_fn(|n| 432.0 * ((n as f64 - 69.0) / 12.0).exp2());
        set_tunings(table.as_ptr());
        set_tuning(450.0, 69);
        set_name(c"Test scale".as_ptr());
        filter(true, 61, -1);

        let mut read = [0.0; 128];
        assert!(client.note_frequencies(&mut read));
        for note in 0..128 {
            let expected = if note == 69 { 450.0 } else { table[note] };
            assert_eq!(read[note], expected, "note {note}");
        }
        assert!(client.should_filter_note(61));
        assert!(!client.should_filter_note(60));
        assert_eq!(client.scale_name().as_deref(), Some("Test scale"));

        deregister();
        assert!(!client.has_master());
        assert!(!client.note_frequencies(&mut read));
    }
}
