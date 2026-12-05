#![allow(unsafe_code, clippy::missing_safety_doc)]

use std::ffi::{CStr, CString, c_char, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::ptr;

use custos_platform::NativePlatform;
use custos_session::{BuildInfo, ScanTicket, Session, SessionError, SessionView};
use serde::Serialize;

pub const CUSTOS_ABI_VERSION: u32 = 1;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustosStatus {
    Ok = 0,
    InvalidArgument = 1,
    NotFound = 2,
    Internal = 3,
    Panic = 4,
}

pub type CustosProgressFn = Option<unsafe extern "C" fn(context: *mut c_void, visited_entries: u64)>;

#[derive(Debug)]
pub struct CustosSession {
    session: Session<NativePlatform>,
}

#[derive(Debug)]
struct Failure {
    status: CustosStatus,
    message: String,
}

impl Failure {
    fn invalid(message: &str) -> Self {
        Self {
            status: CustosStatus::InvalidArgument,
            message: message.to_owned(),
        }
    }

    fn internal(message: &str) -> Self {
        Self {
            status: CustosStatus::Internal,
            message: message.to_owned(),
        }
    }
}

impl From<SessionError> for Failure {
    fn from(error: SessionError) -> Self {
        let status = match error {
            SessionError::InvalidPath | SessionError::UnknownClass => CustosStatus::InvalidArgument,
            SessionError::UnknownGrant
            | SessionError::UnknownExclusion
            | SessionError::UnknownFinding
            | SessionError::UnknownCustodyItem => CustosStatus::NotFound,
            SessionError::Poisoned | SessionError::Mutation(_) => CustosStatus::Internal,
        };
        Self {
            status,
            message: error.to_string(),
        }
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    status: &'static str,
    message: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GrantAdded {
    grant_id: i64,
    view: SessionView,
}

#[derive(Serialize)]
struct ScanStarted {
    ticket: ScanTicket,
    view: SessionView,
}

#[derive(Serialize)]
struct ScanResult {
    outcome: custos_session::ScanOutcome,
    view: SessionView,
}

fn status_name(status: CustosStatus) -> &'static str {
    match status {
        CustosStatus::Ok => "ok",
        CustosStatus::InvalidArgument => "invalidArgument",
        CustosStatus::NotFound => "notFound",
        CustosStatus::Internal => "internal",
        CustosStatus::Panic => "panic",
    }
}

fn encode<T: Serialize>(value: &T) -> Result<String, Failure> {
    serde_json::to_string(value).map_err(|_| Failure::internal("Custos could not encode a response."))
}

fn error_json(status: CustosStatus, message: &str) -> String {
    serde_json::to_string(&ErrorBody {
        status: status_name(status),
        message,
    })
    .unwrap_or_else(|_| String::from("{\"status\":\"internal\",\"message\":\"\"}"))
}

fn into_c_string(json: String) -> *mut c_char {
    CString::new(json)
        .map(CString::into_raw)
        .unwrap_or(ptr::null_mut())
}

unsafe fn respond(
    out_json: *mut *mut c_char,
    body: impl FnOnce() -> Result<String, Failure>,
) -> CustosStatus {
    if out_json.is_null() {
        return CustosStatus::InvalidArgument;
    }
    unsafe { out_json.write(ptr::null_mut()) };
    let (status, json) = match catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(json)) => (CustosStatus::Ok, json),
        Ok(Err(failure)) => (failure.status, error_json(failure.status, &failure.message)),
        Err(_) => (
            CustosStatus::Panic,
            error_json(
                CustosStatus::Panic,
                "Custos stopped this request after an internal error.",
            ),
        ),
    };
    let raw = into_c_string(json);
    if raw.is_null() {
        return CustosStatus::Internal;
    }
    unsafe { out_json.write(raw) };
    status
}

unsafe fn read_str<'a>(value: *const c_char, what: &str) -> Result<&'a str, Failure> {
    if value.is_null() {
        return Err(Failure::invalid(&format!("The {what} is missing.")));
    }
    unsafe { CStr::from_ptr(value) }
        .to_str()
        .map_err(|_| Failure::invalid(&format!("The {what} is not valid UTF-8 text.")))
}

unsafe fn session_ref<'a>(session: *const CustosSession) -> Result<&'a Session<NativePlatform>, Failure> {
    if session.is_null() {
        return Err(Failure::invalid("The session handle is missing."));
    }
    Ok(unsafe { &(*session).session })
}

#[unsafe(no_mangle)]
pub extern "C" fn custos_abi_version() -> u32 {
    CUSTOS_ABI_VERSION
}

#[unsafe(no_mangle)]
pub extern "C" fn custos_build_info_json() -> *mut c_char {
    catch_unwind(|| encode(&BuildInfo::current()).ok())
        .ok()
        .flatten()
        .map(into_c_string)
        .unwrap_or(ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "C" fn custos_host_facts_json() -> *mut c_char {
    catch_unwind(|| encode(&custos_platform::host_facts()).ok())
        .ok()
        .flatten()
        .map(into_c_string)
        .unwrap_or(ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "C" fn custos_capabilities_json() -> *mut c_char {
    catch_unwind(|| encode(&custos_platform::platform_capabilities()).ok())
        .ok()
        .flatten()
        .map(into_c_string)
        .unwrap_or(ptr::null_mut())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_string_free(value: *mut c_char) {
    if !value.is_null() {
        drop(unsafe { CString::from_raw(value) });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_open(
    state_directory: *const c_char,
    out_session: *mut *mut CustosSession,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    if out_session.is_null() {
        return unsafe {
            respond(out_json, || {
                Err(Failure::invalid("The session output pointer is missing."))
            })
        };
    }
    unsafe { out_session.write(ptr::null_mut()) };
    unsafe {
        respond(out_json, || {
            let session = if state_directory.is_null() {
                Session::in_memory(
                    custos_platform::native(),
                    "Custos could not open its local settings folder. Scanning still works until you quit, and nothing will be saved.",
                )
            } else {
                let directory = read_str(state_directory, "settings folder")?;
                if !directory.starts_with('/') {
                    return Err(Failure::invalid("The settings folder must be an absolute path."));
                }
                Session::open(custos_platform::native(), Path::new(directory))
            };
            let json = encode(&session.view()?)?;
            out_session.write(Box::into_raw(Box::new(CustosSession { session })));
            Ok(json)
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_free(session: *mut CustosSession) {
    if !session.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(session) })));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_view(
    session: *const CustosSession,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe { respond(out_json, || encode(&session_ref(session)?.view()?)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_add_grant(
    session: *const CustosSession,
    path: *const c_char,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            let session = session_ref(session)?;
            let (grant_id, view) = session.add_grant(read_str(path, "folder path")?)?;
            encode(&GrantAdded { grant_id, view })
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_revoke_grant(
    session: *const CustosSession,
    grant_id: i64,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            encode(&session_ref(session)?.revoke_grant(grant_id)?)
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_add_exclusion(
    session: *const CustosSession,
    grant_id: i64,
    relative_path: *const c_char,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            let session = session_ref(session)?;
            encode(&session.add_exclusion(grant_id, read_str(relative_path, "relative path")?)?)
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_remove_exclusion(
    session: *const CustosSession,
    exclusion_id: i64,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            encode(&session_ref(session)?.remove_exclusion(exclusion_id)?)
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_add_class_exclusion(
    session: *const CustosSession,
    grant_id: i64,
    all_folders: bool,
    kind: *const c_char,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            let session = session_ref(session)?;
            let scope = if all_folders { None } else { Some(grant_id) };
            encode(&session.add_class_exclusion(scope, read_str(kind, "finding class")?)?)
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_remove_class_exclusion(
    session: *const CustosSession,
    exclusion_id: i64,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            encode(&session_ref(session)?.remove_class_exclusion(exclusion_id)?)
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_clear_activity(
    session: *const CustosSession,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe { respond(out_json, || encode(&session_ref(session)?.clear_activity()?)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_begin_scan(
    session: *const CustosSession,
    grant_id: i64,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            let session = session_ref(session)?;
            let ticket = session.begin_scan(grant_id)?;
            encode(&ScanStarted {
                ticket,
                view: session.view()?,
            })
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_run_scan(
    session: *const CustosSession,
    grant_id: i64,
    generation: u64,
    progress: CustosProgressFn,
    context: *mut c_void,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            let session = session_ref(session)?;
            let mut report = |visited: u64| {
                if let Some(callback) = progress {
                    callback(context, visited);
                }
            };
            let outcome = session.run_scan(ScanTicket { grant_id, generation }, &mut report)?;
            let view = session.view()?;
            encode(&ScanResult { outcome, view })
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_cancel_scan(
    session: *const CustosSession,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe { respond(out_json, || encode(&session_ref(session)?.cancel_scan()?)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_snapshot(
    session: *const CustosSession,
    grant_id: i64,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe { respond(out_json, || encode(&session_ref(session)?.snapshot(grant_id)?)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_plan(
    session: *const CustosSession,
    grant_id: i64,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe { respond(out_json, || encode(&session_ref(session)?.plan(grant_id)?)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_move(
    session: *const CustosSession,
    grant_id: i64,
    finding_id: *const c_char,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            let finding_id = read_str(finding_id, "finding id")?;
            encode(&session_ref(session)?.move_finding(grant_id, finding_id)?)
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_restore(
    session: *const CustosSession,
    custody_item_id: i64,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe {
        respond(out_json, || {
            encode(&session_ref(session)?.restore_custody(custody_item_id)?)
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn custos_session_list_custody(
    session: *const CustosSession,
    out_json: *mut *mut c_char,
) -> CustosStatus {
    unsafe { respond(out_json, || encode(&session_ref(session)?.list_custody()?)) }
}

#[cfg(test)]
mod tests;
