//! 可信可执行文件校验。移植自 xiaotang-daozai 的 `messenger/trust.rs`（MIT）。
//!
//! 用 WinVerifyTrust 校验 Authenticode 签名并核对签名者 CN，同时持有文件句柄，
//! 防止校验通过后被替换。启动飞书/Lark 的部分（`launch_feishu`）尚未移植。
// Ported from xiaotang-daozai (MIT) — see NOTICE.
pub mod trust {
    use std::{
        ffi::OsStr,
        fs::{File, OpenOptions},
        mem::size_of,
        os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
        path::Path,
    };
    use windows::{
        core::PCWSTR,
        Win32::{
            Foundation::{HANDLE, HWND, INVALID_HANDLE_VALUE},
            Security::{
                Cryptography::{CertGetNameStringW, CERT_NAME_ATTR_TYPE, szOID_COMMON_NAME},
                WinTrust::{
                    WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE, WTD_STATEACTION_CLOSE,
                    WTD_STATEACTION_VERIFY, WTD_UI_NONE, WINTRUST_ACTION_GENERIC_VERIFY_V2,
                    WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
                    WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain,
                    WTHelperProvDataFromStateData, WinVerifyTrust,
                },
            },
            Storage::FileSystem::FILE_SHARE_READ,
        },
    };

    fn wide(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(Some(0)).collect()
    }

    // Modified for k-island: edition 2024 显式 unsafe 块。
    unsafe fn signer_matches(state: HANDLE, expected: impl FnOnce(&str) -> bool) -> bool {
        let provider = unsafe { WTHelperProvDataFromStateData(state) };
        if provider.is_null() {
            return false;
        }
        let signer = unsafe { WTHelperGetProvSignerFromChain(provider, 0, false, 0) };
        if signer.is_null() {
            return false;
        }
        let Some(cert) = (unsafe { WTHelperGetProvCertFromChain(signer, 0).as_ref() }) else {
            return false;
        };
        if cert.pCert.is_null() {
            return false;
        }
        let mut name = [0u16; 128];
        let count = unsafe {
            CertGetNameStringW(
                cert.pCert,
                CERT_NAME_ATTR_TYPE,
                0,
                Some(szOID_COMMON_NAME.as_ptr().cast()),
                Some(&mut name),
            )
        } as usize;
        count > 1
            && count <= name.len()
            && String::from_utf16(&name[..count - 1]).is_ok_and(|name| expected(&name))
    }

    unsafe fn trusted_file(
        path: PCWSTR,
        file: HANDLE,
        expected: impl FnOnce(&str) -> bool,
    ) -> bool {
        let mut info = WINTRUST_FILE_INFO {
            cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
            pcwszFilePath: path,
            hFile: file,
            ..Default::default()
        };
        let mut trust = WINTRUST_DATA {
            cbStruct: size_of::<WINTRUST_DATA>() as u32,
            dwUIChoice: WTD_UI_NONE,
            dwUnionChoice: WTD_CHOICE_FILE,
            Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
            dwStateAction: WTD_STATEACTION_VERIFY,
            dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
            ..Default::default()
        };
        let mut policy = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let no_window = HWND(INVALID_HANDLE_VALUE.0);
        let trusted = unsafe {
            WinVerifyTrust(
                no_window,
                &mut policy,
                (&mut trust as *mut WINTRUST_DATA).cast(),
            )
        } == 0
            && unsafe { signer_matches(trust.hWVTStateData, expected) };
        trust.dwStateAction = WTD_STATEACTION_CLOSE;
        let _ = unsafe {
            WinVerifyTrust(
                no_window,
                &mut policy,
                (&mut trust as *mut WINTRUST_DATA).cast(),
            )
        };
        trusted
    }

    /// 打开文件并校验其 Authenticode 签名与签名者 CN；通过时返回持有的只读句柄。
    pub fn lock_signed_executable(
        path: &Path,
        expected: impl FnOnce(&str) -> bool,
    ) -> Option<File> {
        let wide_path = wide(path.as_os_str());
        let file = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ.0)
            .open(path)
            .ok()?;
        // 启动结束前持有这个句柄，签名通过的文件不能被替换。
        unsafe {
            trusted_file(
                PCWSTR(wide_path.as_ptr()),
                HANDLE(file.as_raw_handle()),
                expected,
            )
        }
        .then_some(file)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn untrusted_current_exe_is_rejected() {
            let file = std::env::current_exe().unwrap();
            let wide_file = wide(file.as_os_str());
            let handle = OpenOptions::new().read(true).open(&file).unwrap();
            assert!(!unsafe {
                trusted_file(
                    PCWSTR(wide_file.as_ptr()),
                    HANDLE(handle.as_raw_handle()),
                    |_| true,
                )
            });
        }
    }
}
