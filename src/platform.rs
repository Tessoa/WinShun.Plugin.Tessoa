//! 只读查询走 tessoa 的公开管道，导航只传独立的命令行参数。
use std::{
    ffi::OsString,
    fs::OpenOptions,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Component, Path, PathBuf, Prefix},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{ERROR_IO_PENDING, ERROR_PIPE_BUSY, GetLastError, HANDLE, HWND},
    Storage::FileSystem::{
        FILE_FLAG_OVERLAPPED, GetFileVersionInfoSizeW, GetFileVersionInfoW, ReadFile,
        SECURITY_IDENTIFICATION, VerQueryValueW, WriteFile,
    },
    System::{
        IO::{CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED},
        Pipes::{GetNamedPipeServerProcessId, WaitNamedPipeW},
        Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW},
        Threading::{
            CreateEventW, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW,
        },
    },
    UI::WindowsAndMessaging::{
        EnumWindows, GW_OWNER, GetClassNameW, GetWindow, GetWindowThreadProcessId, IsWindowVisible,
    },
};

#[derive(Debug, Clone)]
pub struct Tab {
    pub hwnd: usize,
    pub pid: u32,
    pub id: u64,
    pub state: char,
    pub path: String,
}

const LIMIT: Duration = Duration::from_millis(900);
const TIMEOUT: &str = "查询 Tessoa 超时，请稍后再试";
const STALE: &str = "Tessoa 窗口或标签页已变化，请重新搜索";

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain([0]).collect()
}

pub fn valid_path(path: &str) -> bool {
    !path.contains(['\0', '\r', '\n', '"'])
        && Path::new(path).is_absolute()
        && matches!(Path::new(path).components().next(), Some(Component::Prefix(p))
            if matches!(p.kind(), Prefix::Disk(_) | Prefix::UNC(_, _)))
}

fn parse(reply: &str, hwnd: usize, pid: u32) -> Result<Vec<Tab>, String> {
    let mut lines = reply.lines();
    let api = lines
        .next()
        .and_then(|s| s.strip_prefix("api "))
        .and_then(|s| s.parse::<u32>().ok());
    if !matches!(api, Some(2..)) {
        return Err("读取标签页需要 Tessoa 0.31.2 或更高版本".into());
    }
    let mut result = Vec::new();
    for line in lines {
        let Some(row) = line.strip_prefix("tab ") else {
            continue;
        };
        let mut parts = row.splitn(3, ' ');
        let Some(id) = parts.next().and_then(|n| n.parse().ok()) else {
            continue;
        };
        let state = match parts.next() {
            Some("c") => 'c',
            Some("v") => 'v',
            Some("b") => 'b',
            _ => continue,
        };
        if let Some(path) = parts.next().filter(|p| valid_path(p)) {
            result.push(Tab {
                hwnd,
                pid,
                id,
                state,
                path: path.to_owned(),
            });
        }
    }
    Ok(result)
}

fn window_pid(hwnd: HWND) -> Option<u32> {
    let mut class = [0u16; 64];
    let mut pid = 0;
    // 仅普通 winit 主窗口。排除 tessoa.picker、旧版带 owner 的选择器和辅助窗口。
    unsafe {
        let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
        if n <= 0
            || !class[..n as usize]
                .iter()
                .copied()
                .eq("Window Class".encode_utf16())
            || IsWindowVisible(hwnd) == 0
            || !GetWindow(hwnd, GW_OWNER).is_null()
            || GetWindowThreadProcessId(hwnd, &mut pid) == 0
        {
            return None;
        }
    }
    Some(pid)
}

fn executable(pid: u32) -> Option<PathBuf> {
    let mut buf = vec![0u16; 32768];
    let mut count = buf.len() as u32;
    unsafe {
        let raw = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if raw.is_null() {
            return None;
        }
        let handle = OwnedHandle::from_raw_handle(raw);
        if QueryFullProcessImageNameW(handle.as_raw_handle(), 0, buf.as_mut_ptr(), &mut count) == 0
        {
            return None;
        }
    }
    let path = PathBuf::from(OsString::from_wide(&buf[..count as usize]));
    is_program(&path).then_some(path)
}

fn is_program(path: &Path) -> bool {
    path.to_str().is_some_and(valid_path)
        && matches!(path.components().next(), Some(Component::Prefix(p))
        if matches!(p.kind(), Prefix::Disk(_)))
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("tessoa.exe"))
}

fn windows() -> Result<Vec<(usize, u32)>, String> {
    unsafe extern "system" fn visit(hwnd: HWND, data: isize) -> i32 {
        if let Some(pid) = window_pid(hwnd) {
            // EnumWindows 同步调用，此处独占借用本次枚举的输出。
            unsafe { &mut *(data as *mut Vec<(usize, u32)>) }.push((hwnd as usize, pid));
        }
        1
    }
    let mut found: Vec<(usize, u32)> = Vec::new();
    if unsafe { EnumWindows(Some(visit), (&mut found as *mut _) as isize) } == 0 {
        return Err("无法枚举 Windows 窗口".into());
    }
    found.retain(|&(_, pid)| executable(pid).is_some());
    Ok(found)
}

fn remaining(deadline: Instant) -> Result<u32, String> {
    let ms = deadline
        .saturating_duration_since(Instant::now())
        .as_millis() as u32;
    if ms == 0 { Err(TIMEOUT.into()) } else { Ok(ms) }
}

fn transfer(
    pipe: HANDLE,
    mut data: &mut [u8],
    writing: bool,
    deadline: Instant,
) -> Result<(), String> {
    while !data.is_empty() {
        let timeout = remaining(deadline)?;
        let mut done = 0;
        // 操作期间不移动缓冲区或 OVERLAPPED；超时取消后也要等内核交还二者。
        unsafe {
            let raw = CreateEventW(null(), 1, 0, null());
            if raw.is_null() {
                return Err("无法创建查询事件".into());
            }
            let event = OwnedHandle::from_raw_handle(raw);
            let mut op = OVERLAPPED {
                hEvent: event.as_raw_handle(),
                ..Default::default()
            };
            let size = data.len() as u32;
            let ok = if writing {
                WriteFile(pipe, data.as_ptr(), size, &mut done, &mut op)
            } else {
                ReadFile(pipe, data.as_mut_ptr(), size, &mut done, &mut op)
            };
            if ok == 0 {
                if GetLastError() != ERROR_IO_PENDING {
                    return Err("Tessoa 查询连接已断开".into());
                }
                if GetOverlappedResultEx(pipe, &op, &mut done, timeout, 0) == 0 {
                    CancelIoEx(pipe, &op);
                    GetOverlappedResult(pipe, &op, &mut done, 1);
                    return Err(TIMEOUT.into());
                }
            }
        }
        if done == 0 || done as usize > data.len() {
            return Err("Tessoa 回应不完整".into());
        }
        data = &mut data[done as usize..];
    }
    Ok(())
}

fn connect(name: &str, pid: u32, deadline: Instant) -> Result<std::fs::File, String> {
    let mut opts = OpenOptions::new();
    opts.read(true)
        .write(true)
        .custom_flags(FILE_FLAG_OVERLAPPED)
        .security_qos_flags(SECURITY_IDENTIFICATION);
    let wait = remaining(deadline)?.min(200);
    let file = opts
        .open(name)
        .or_else(|e| {
            if e.raw_os_error() == Some(ERROR_PIPE_BUSY as i32)
                && unsafe { WaitNamedPipeW(wide(name).as_ptr(), wait) } != 0
            {
                opts.open(name)
            } else {
                Err(e)
            }
        })
        .map_err(|_| "无法连接 Tessoa，请确认它已启动且权限相同")?;
    let pipe = file.as_raw_handle();
    let mut server = 0;
    if unsafe { GetNamedPipeServerProcessId(pipe, &mut server) } == 0 || server != pid {
        return Err("Tessoa 管道与窗口所属进程不一致".into());
    }
    Ok(file)
}

fn query(hwnd: usize, pid: u32, deadline: Instant) -> Result<Vec<Tab>, String> {
    let file = connect(&format!(r"\\.\pipe\tessoa.q.{pid}"), pid, deadline)?;
    let pipe = file.as_raw_handle();
    let request = format!("v 1\nop query-tabs\nhwnd {hwnd}\n");
    let mut packet = (request.len() as u32).to_le_bytes().to_vec();
    packet.extend_from_slice(request.as_bytes());
    transfer(pipe, &mut packet, true, deadline)?;
    let mut head = [0; 4];
    transfer(pipe, &mut head, false, deadline)?;
    let len = u32::from_le_bytes(head) as usize;
    if len > 1024 * 1024 {
        return Err("Tessoa 回应超过大小限制".into());
    }
    let mut body = vec![0; len];
    transfer(pipe, &mut body, false, deadline)?;
    if window_pid(hwnd as HWND) != Some(pid) {
        return Err(STALE.into());
    }
    parse(
        std::str::from_utf8(&body).map_err(|_| "无法读取 Tessoa 返回的文字")?,
        hwnd,
        pid,
    )
}

/// EnumWindows 按 Z 序给出顶层窗口。只问第一扇，当前页为空也不能用别页替代。
pub fn current() -> Result<Tab, String> {
    let deadline = Instant::now() + LIMIT;
    let (hwnd, pid) = windows()?
        .into_iter()
        .next()
        .ok_or("请先打开 Tessoa 主窗口")?;
    current_tab(query(hwnd, pid, deadline)?)
}

fn current_tab(rows: Vec<Tab>) -> Result<Tab, String> {
    rows.into_iter()
        .find(|tab| tab.state == 'c')
        .ok_or_else(|| "Tessoa 当前页不是文件夹，请先切换到文件夹标签页".into())
}

pub fn tabs() -> Result<Vec<Tab>, String> {
    let deadline = Instant::now() + LIMIT;
    let mut result = Vec::new();
    let mut problem = None;
    for (hwnd, pid) in windows()? {
        match query(hwnd, pid, deadline) {
            Ok(rows) => result.extend(rows),
            Err(e) => problem = Some(e),
        }
        if Instant::now() >= deadline {
            break;
        }
    }
    if result.is_empty() {
        if let Some(e) = problem {
            return Err(e);
        }
    }
    Ok(result)
}

fn installed() -> Option<PathBuf> {
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\tessoa");
    let mut buf = vec![0u16; 32768];
    let mut bytes = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            wide("InstallLocation").as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 || bytes <= 2 {
        return None;
    }
    let mut path = PathBuf::from(OsString::from_wide(&buf[..bytes as usize / 2 - 1]));
    path.push("tessoa.exe");
    Some(path)
}

fn supported(path: &Path) -> bool {
    if !is_program(path) {
        return false;
    }
    let file: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let size = unsafe { GetFileVersionInfoSizeW(file.as_ptr(), null_mut()) };
    if size == 0 || size > 1024 * 1024 {
        return false;
    }
    let mut info = vec![0u16; (size as usize).div_ceil(2)];
    if unsafe { GetFileVersionInfoW(file.as_ptr(), 0, size, info.as_mut_ptr().cast()) } == 0 {
        return false;
    }
    // Translation 以字节计数，Comments 以含终止符的 UTF-16 单元计数。
    let field = |key: &str, bytes: bool| -> Option<&[u16]> {
        let mut value = null_mut();
        let mut n = 0;
        if unsafe { VerQueryValueW(info.as_ptr().cast(), wide(key).as_ptr(), &mut value, &mut n) }
            == 0
        {
            return None;
        }
        let offset = (value as usize).checked_sub(info.as_ptr() as usize)? / 2;
        let len = if bytes { n / 2 } else { n } as usize;
        info.get(offset..offset.checked_add(len)?)
    };
    let Some(languages) = field(r"\VarFileInfo\Translation", true) else {
        return false;
    };
    languages.chunks_exact(2).any(|pair| {
        let key = format!(r"\StringFileInfo\{:04x}{:04x}\Comments", pair[0], pair[1]);
        field(&key, false).is_some_and(|value| value == wide("tessoa-file-app-api=1"))
    })
}

/// 返回给 Win顺 的 open 动作；插件进程不直接启动 Tessoa。
pub fn prepare(
    path: &str,
    reveal: bool,
    tab: Option<&Tab>,
    configured: &str,
) -> Result<String, String> {
    if !valid_path(path) {
        return Err("请指定文件或文件夹的绝对路径".into());
    }
    let target = Path::new(path)
        .metadata()
        .map_err(|_| "目标不存在或无法访问")?;
    if !reveal && !target.is_dir() {
        return Err("请选择文件夹，或改用定位文件".into());
    }
    let exe = program(tab, configured)?;
    if let Some(tab) = tab {
        let now = query(tab.hwnd, tab.pid, Instant::now() + LIMIT)?;
        if !now.iter().any(|t| t.id == tab.id && t.path == tab.path) {
            return Err(STALE.into());
        }
    }
    Ok(exe)
}

/// 指名标签页时用它所属进程的可执行文件，避免便携版与安装版互相误投。
pub fn program(tab: Option<&Tab>, configured: &str) -> Result<String, String> {
    let exe = if let Some(tab) = tab {
        if window_pid(tab.hwnd as HWND) != Some(tab.pid) {
            return Err(STALE.into());
        }
        executable(tab.pid).ok_or(STALE)?
    } else if !configured.trim().is_empty() {
        PathBuf::from(configured.trim().trim_matches('"'))
    } else {
        windows()?
            .into_iter()
            .find_map(|(_, pid)| executable(pid))
            .or_else(installed)
            .ok_or("未找到 Tessoa，请先打开主窗口或在插件设置中指定 tessoa.exe")?
    };
    if !supported(&exe) {
        return Err("请检查 tessoa.exe 的路径，或更新到支持文件应用接口的版本".into());
    }
    exe.into_os_string()
        .into_string()
        .map_err(|_| "无法读取 Tessoa 程序路径".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local_pipe(suffix: &str) -> (std::fs::File, String) {
        use windows_sys::Win32::{
            Foundation::INVALID_HANDLE_VALUE,
            Storage::FileSystem::PIPE_ACCESS_DUPLEX,
            System::Pipes::{CreateNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS},
        };
        let name = format!(
            r"\\.\pipe\winshun-tessoa-test-{}-{suffix}",
            std::process::id()
        );
        unsafe {
            let raw = CreateNamedPipeW(
                wide(&name).as_ptr(),
                PIPE_ACCESS_DUPLEX,
                PIPE_REJECT_REMOTE_CLIENTS,
                1,
                4096,
                4096,
                0,
                null(),
            );
            assert_ne!(raw, INVALID_HANDLE_VALUE);
            (std::fs::File::from_raw_handle(raw), name)
        }
    }

    #[test]
    fn pipe_checks_server_and_cancels_a_stalled_read() {
        use std::io::{Read, Write};
        let (_server, other) = local_pipe("wrong-pid");
        assert!(connect(&other, 0, Instant::now() + LIMIT).is_err());
        let (mut server, name) = local_pipe("io");
        let deadline = Instant::now() + LIMIT;
        let file = connect(&name, std::process::id(), deadline).unwrap();
        let pipe = file.as_raw_handle();
        transfer(pipe, &mut [1, 2], true, deadline).unwrap();
        let mut bytes = [0; 2];
        server.read_exact(&mut bytes).unwrap();
        assert_eq!(bytes, [1, 2]);
        server.write_all(&[3, 4]).unwrap();
        transfer(pipe, &mut bytes, false, deadline).unwrap();
        assert_eq!(bytes, [3, 4]);
        let until = Instant::now() + Duration::from_millis(25);
        assert_eq!(
            transfer(pipe, &mut bytes, false, until),
            Err(TIMEOUT.into())
        );
    }

    #[test]
    fn tabs_preserve_paths_and_window() {
        let rows = parse(
            "api 3\ntab 8 c D:\\中文 目录\ntab 9 v \\\\nas\\share\ntab 11 b C:\\\nfuture x\n",
            19,
            71,
        )
        .unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].path, r"D:\中文 目录");
        assert_eq!(
            (rows[1].hwnd, rows[1].pid, rows[1].id, rows[1].state),
            (19, 71, 9, 'v')
        );
        assert_eq!(rows[2].state, 'b');
        assert_eq!(current_tab(rows).unwrap().id, 8);
    }

    #[test]
    fn virtual_page_never_borrows_another_pane_or_tab() {
        let rows = parse("api 2\ntab 1 v C:\\visible\ntab 2 b D:\\other\n", 8, 20).unwrap();
        assert!(current_tab(rows).is_err());
    }

    #[test]
    fn reject_old_apis_and_invalid_paths() {
        assert!(parse("", 1, 1).is_err());
        assert!(parse("api 1\n", 1, 1).is_err());
        assert!(
            parse(
                "api 2\ntab 1 c C:relative\ntab x v C:\\\ntab 3 b \\\\.\\pipe\\a\ntab 4 z D:\\\n",
                1,
                1
            )
            .unwrap()
            .is_empty()
        );
        assert!(!is_program(Path::new("tessoa.exe")));
        assert!(!is_program(Path::new("C:\\a\0\\tessoa.exe")));
        assert!(!is_program(Path::new(r"C:\tools\tessoa-picker.exe")));
        assert!(!supported(&std::env::current_exe().unwrap()));
    }

    #[test]
    fn stale_tab_never_falls_back_to_configured_executable() {
        let dir = std::env::current_dir().unwrap();
        let path = dir.to_str().unwrap();
        let tab = Tab {
            hwnd: 0,
            pid: 0,
            id: 1,
            state: 'c',
            path: path.to_owned(),
        };
        assert_eq!(prepare(path, false, Some(&tab), "bogus"), Err(STALE.into()));
    }

    #[test]
    #[ignore = "设置 TESSOA_TEST_EXE 指向真实 tessoa.exe，只检查版本，不启动程序"]
    fn installed_version_marker() {
        let exe = std::env::var("TESSOA_TEST_EXE").unwrap();
        let dir = std::env::current_dir().unwrap();
        assert_eq!(
            prepare(dir.to_str().unwrap(), false, None, &exe).unwrap(),
            exe
        );
    }
}
