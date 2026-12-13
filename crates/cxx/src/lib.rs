//! C++ INSIDE THE RUST ENGINE.
//!
//! Firebird's own C++ linked into a Rust process, so a converted piece is
//! checked against the original in ONE process, with no server and no
//! wire between them. Three ways in:
//!
//! - [call] - a C++ SNIPPET by name, text in and text out. The snippets
//!   live in `cpp/snippets/*.cpp`; each is a few lines over the Firebird
//!   headers (see `cpp/fc_cxx.h`). Dropping a file there is all it takes.
//!   The ones shipped reach the client library's utilities - the engine's
//!   date, time, DECFLOAT and INT128 code - without a database.
//! - [Engine] - the EMBEDDED engine, attached in this process. [Engine::eval]
//!   evaluates one SQL expression with the C++ engine; [Engine::query]
//!   runs any statement, every column arriving as text.
//! - both together with `fire-crab-udr`: `tests/differential.rs` asks the
//!   C++ side and the Rust registry the same question and compares.
//!
//! The mirror image - Rust running inside the C++ engine - is the
//! `fire-crab-udr` crate.
//!
//! Built on a box with no Firebird (see `build.rs`) everything here
//! answers `Err("...not available...")` and [available] is false.

/// Is the C++ side compiled in?
pub fn available() -> bool {
    cfg!(not(fc_cxx_off))
}

/// Are the ENGINE-INTERNAL snippets (`cpp/internal/`) compiled in? They
/// need `FIREBIRD_BUILD` at build time: a configured and built Firebird
/// source tree, whose objects they are linked with.
pub fn internal() -> bool {
    cfg!(fc_cxx_internal)
}

/// A result set: every value as the bytes of its text (OCTETS as-is).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rows {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Option<Vec<u8>>>>,
}

impl Rows {
    /// row `r`, column `c` as text (lossy for OCTETS); None for SQL NULL
    pub fn text(&self, r: usize, c: usize) -> Option<String> {
        self.rows.get(r)?.get(c)?.as_ref().map(|b| String::from_utf8_lossy(b).into_owned())
    }

    /// every row rendered `a|b|<null>`
    pub fn lines(&self) -> Vec<String> {
        (0..self.rows.len())
            .map(|r| {
                (0..self.columns.len())
                    .map(|c| self.text(r, c).unwrap_or_else(|| "<null>".into()))
                    .collect::<Vec<_>>()
                    .join("|")
            })
            .collect()
    }
}

#[cfg(not(fc_cxx_off))]
mod ffi {
    use std::os::raw::{c_char, c_int, c_void};
    extern "C" {
        pub fn fc_cxx_free(p: *mut c_void);
        pub fn fc_cxx_names() -> *mut c_char;
        pub fn fc_cxx_call(
            name: *const c_char,
            argc: c_int,
            argv: *const *const c_char,
            lens: *const usize,
            out: *mut *mut c_char,
            outlen: *mut usize,
            err: *mut *mut c_char,
        ) -> c_int;
        pub fn fc_cxx_attach(db: *const c_char, create: c_int, err: *mut *mut c_char) -> *mut c_void;
        pub fn fc_cxx_detach(h: *mut c_void);
        #[cfg(fc_cxx_internal)]
        pub fn fc_cxx_attach_linked(db: *const c_char, err: *mut *mut c_char) -> *mut c_void;
        pub fn fc_cxx_query(
            h: *mut c_void,
            sql: *const c_char,
            out: *mut *mut c_char,
            outlen: *mut usize,
            err: *mut *mut c_char,
        ) -> c_int;
    }
}

#[cfg(not(fc_cxx_off))]
mod on {
    use super::{ffi, Rows};
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_void};

    unsafe fn take(p: *mut c_char) -> String {
        let s = CStr::from_ptr(p).to_string_lossy().into_owned();
        ffi::fc_cxx_free(p as *mut c_void);
        s
    }

    fn cstr(s: &str) -> Result<CString, String> {
        CString::new(s).map_err(|_| "a NUL byte in the text".to_string())
    }

    pub fn names() -> Vec<String> {
        unsafe { take(ffi::fc_cxx_names()) }.lines().map(|s| s.to_string()).collect()
    }

    pub fn call(name: &str, args: &[Option<&str>]) -> Result<Option<String>, String> {
        let name_c = cstr(name)?;
        let argv: Vec<*const c_char> =
            args.iter().map(|a| a.map_or(std::ptr::null(), |s| s.as_ptr() as *const c_char)).collect();
        let lens: Vec<usize> = args.iter().map(|a| a.map_or(0, |s| s.len())).collect();
        let (mut out, mut outlen, mut err) = (std::ptr::null_mut(), 0usize, std::ptr::null_mut());
        let rc = unsafe {
            ffi::fc_cxx_call(name_c.as_ptr(), args.len() as i32, argv.as_ptr(), lens.as_ptr(), &mut out, &mut outlen, &mut err)
        };
        match rc {
            0 => unsafe {
                let s = String::from_utf8_lossy(std::slice::from_raw_parts(out as *const u8, outlen)).into_owned();
                ffi::fc_cxx_free(out as *mut c_void);
                Ok(Some(s))
            },
            1 => Ok(None),
            -2 => Err(format!("no C++ snippet named '{}' (fire_crab_cxx::names() lists them)", name)),
            _ => Err(unsafe { take(err) }),
        }
    }

    pub struct Handle(pub *mut c_void);

    pub fn attach(path: &str, create: bool) -> Result<Handle, String> {
        let p = cstr(path)?;
        let mut err = std::ptr::null_mut();
        let h = unsafe { ffi::fc_cxx_attach(p.as_ptr(), create as i32, &mut err) };
        if h.is_null() {
            return Err(unsafe { take(err) });
        }
        Ok(Handle(h))
    }

    pub fn detach(h: &Handle) {
        unsafe { ffi::fc_cxx_detach(h.0) }
    }

    #[cfg(fc_cxx_internal)]
    pub fn attach_linked(path: &str) -> Result<Handle, String> {
        let p = cstr(path)?;
        let mut err = std::ptr::null_mut();
        let h = unsafe { ffi::fc_cxx_attach_linked(p.as_ptr(), &mut err) };
        if h.is_null() {
            return Err(unsafe { take(err) });
        }
        Ok(Handle(h))
    }

    #[cfg(not(fc_cxx_internal))]
    pub fn attach_linked(_: &str) -> Result<Handle, String> {
        Err("fire-crab-cxx was built without FIREBIRD_BUILD: no engine is linked into this process".into())
    }

    pub fn query(h: &Handle, sql: &str) -> Result<Rows, String> {
        let s = cstr(sql)?;
        let (mut out, mut outlen, mut err) = (std::ptr::null_mut(), 0usize, std::ptr::null_mut());
        if unsafe { ffi::fc_cxx_query(h.0, s.as_ptr(), &mut out, &mut outlen, &mut err) } != 0 {
            return Err(unsafe { take(err) });
        }
        let buf = unsafe { std::slice::from_raw_parts(out as *const u8, outlen) }.to_vec();
        unsafe { ffi::fc_cxx_free(out as *mut c_void) };
        let mut at = 0usize;
        let i32_at = |at: &mut usize| {
            let v = i32::from_ne_bytes(buf[*at..*at + 4].try_into().unwrap());
            *at += 4;
            v
        };
        let n = i32_at(&mut at) as usize;
        let mut rows = Rows::default();
        for _ in 0..n {
            let l = i32_at(&mut at) as usize;
            rows.columns.push(String::from_utf8_lossy(&buf[at..at + l]).into_owned());
            at += l;
        }
        while buf[at] == 1 {
            at += 1;
            let mut row = Vec::with_capacity(n);
            for _ in 0..n {
                let l = i32_at(&mut at);
                if l < 0 {
                    row.push(None);
                } else {
                    row.push(Some(buf[at..at + l as usize].to_vec()));
                    at += l as usize;
                }
            }
            rows.rows.push(row);
        }
        Ok(rows)
    }
}

#[cfg(fc_cxx_off)]
mod on {
    use super::Rows;
    const OFF: &str = "fire-crab-cxx was built without Firebird: the C++ side is not available";
    pub fn names() -> Vec<String> {
        Vec::new()
    }
    pub fn call(_: &str, _: &[Option<&str>]) -> Result<Option<String>, String> {
        Err(OFF.into())
    }
    pub struct Handle(pub ());
    pub fn attach(_: &str, _: bool) -> Result<Handle, String> {
        Err(OFF.into())
    }
    pub fn detach(_: &Handle) {}
    pub fn attach_linked(_: &str) -> Result<Handle, String> {
        Err(OFF.into())
    }
    pub fn query(_: &Handle, _: &str) -> Result<Rows, String> {
        Err(OFF.into())
    }
}

/// The C++ snippets compiled in, by name.
pub fn names() -> Vec<String> {
    on::names()
}

/// Run a C++ snippet. `None` arguments are NULL; `Ok(None)` is a NULL
/// answer; `Err` carries the engine's message (`[gds codes] text`) or the
/// snippet's own.
pub fn call(name: &str, args: &[Option<&str>]) -> Result<Option<String>, String> {
    on::call(name, args)
}

/// [call] for the common case: no NULLs either way.
pub fn call_text(name: &str, args: &[&str]) -> Result<String, String> {
    let a: Vec<Option<&str>> = args.iter().map(|s| Some(*s)).collect();
    call(name, &a)?.ok_or_else(|| format!("'{}' answered NULL", name))
}

/// The embedded C++ engine attached to one database file, in this process.
/// Detached on drop. One statement is one committed transaction.
pub struct Engine {
    h: on::Handle,
    scratch: Option<std::path::PathBuf>,
}

impl Engine {
    /// attach an existing database file
    pub fn attach(path: &str) -> Result<Engine, String> {
        Ok(Engine { h: on::attach(path, false)?, scratch: None })
    }

    /// attach an existing database file with THE ENGINE CODE LINKED INTO
    /// THIS PROCESS (needs [internal]) rather than the installed engine the
    /// client library loads: the same statements, run by objects a
    /// debugger, a sanitizer or a wrapped symbol can reach. The engine-
    /// internal snippets named `live.*` attach the same way.
    pub fn linked(path: &str) -> Result<Engine, String> {
        Ok(Engine { h: on::attach_linked(path)?, scratch: None })
    }

    /// create a database file and attach it
    pub fn create(path: &str) -> Result<Engine, String> {
        Ok(Engine { h: on::attach(path, true)?, scratch: None })
    }

    /// a fresh database of its own under the temp directory, removed on drop
    pub fn scratch() -> Result<Engine, String> {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("fc-cxx-{}-{}.fdb", std::process::id(), n));
        let _ = std::fs::remove_file(&p);
        let mut e = Engine::create(&p.to_string_lossy())?;
        e.scratch = Some(p);
        Ok(e)
    }

    /// run one statement; a SELECT's rows, a singleton's one row, or none
    pub fn query(&self, sql: &str) -> Result<Rows, String> {
        on::query(&self.h, sql)
    }

    /// run one statement for its effect
    pub fn exec(&self, sql: &str) -> Result<(), String> {
        self.query(sql).map(|_| ())
    }

    /// evaluate ONE SQL expression with the C++ engine: its text, or None
    /// for NULL (`SELECT <expr> FROM RDB$DATABASE`)
    pub fn eval(&self, expr: &str) -> Result<Option<String>, String> {
        let r = self.query(&format!("SELECT {} FROM RDB$DATABASE", expr))?;
        Ok(r.text(0, 0))
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        on::detach(&self.h);
        if let Some(p) = &self.scratch {
            let _ = std::fs::remove_file(p);
        }
    }
}
