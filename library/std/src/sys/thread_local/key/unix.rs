use crate::ffi::c_void;
use crate::mem;

pub type Key = libc::pthread_key_t;

#[inline]
pub fn create(dtor: Option<unsafe extern "C" fn(*mut c_void)>) -> Key {
    let mut key = 0;
    assert_eq!(unsafe { libc::pthread_key_create(&mut key, dtor) }, 0);
    key
}

#[inline]
pub unsafe fn set(key: Key, value: *mut c_void) {
    let r = unsafe { libc::pthread_setspecific(key, value) };
    debug_assert_eq!(r, 0);
}

#[inline]
#[cfg(any(not(target_thread_local), test))]
pub unsafe fn get(key: Key) -> *mut c_void {
    unsafe { libc::pthread_getspecific(key) }
}

#[inline]
pub unsafe fn destroy(key: Key) {
    let r = unsafe { libc::pthread_key_delete(key) };
    debug_assert_eq!(r, 0);
}
