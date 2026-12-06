//! Owns the process tree of one download.
//!
//! `Child::kill` reaches yt-dlp only; the `ffmpeg` it spawns to merge streams keeps running, and so
//! does everything either of them started if the GUI itself is killed from Task Manager. A Job
//! Object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is the only construct that covers both: closing
//! the handle — whether by dropping it, by exiting normally, or by the process being terminated —
//! ends every process inside.

#[cfg(windows)]
pub use win::ProcessTree;

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// A job holding one child and its descendants; dropping it terminates the whole tree.
    pub struct ProcessTree(HANDLE);

    // A Win32 handle is owned, not borrowed, and carries no thread affinity of its own.
    unsafe impl Send for ProcessTree {}

    impl ProcessTree {
        /// Moves a freshly spawned child into a new job.
        ///
        /// Returns `None` when the OS refuses — a child that already belongs to a job we may not
        /// modify answers `ERROR_ACCESS_DENIED` — and the caller then keeps the plain `kill()`
        /// behaviour instead of failing the download.
        pub fn attach(child: &Child) -> Option<Self> {
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return None;
                }

                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let sized = SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if sized == 0 {
                    CloseHandle(job);
                    return None;
                }

                if AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) == 0 {
                    CloseHandle(job);
                    return None;
                }

                Some(Self(job))
            }
        }
    }

    impl Drop for ProcessTree {
        fn drop(&mut self) {
            // KILL_ON_JOB_CLOSE does the work; the explicit close is what triggers it.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

/// Other platforms reap children on their own: the shell does not outlive its children, and a
/// killed parent takes the session down with it.
#[cfg(not(windows))]
pub struct ProcessTree;

#[cfg(not(windows))]
impl ProcessTree {
    pub fn attach(_child: &std::process::Child) -> Option<Self> {
        None
    }
}
