//! Finds out whether ROB RUN is running or in front. Only reads the Windows process list
//! and never opens the game process itself.

use std::{mem, ptr};
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, SW_SHOWNORMAL};

const GAME_EXE: &str = "ROB RUN.exe";
const STARTER_EXE: &str = "start_protected_game.exe";
const GAME_FOLDER: &str = "\\rob run\\";
const STEAM_URL: &str = "steam://rungameid/4262460";

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Process ids of ROB RUN, and whether the game or its starter is running at all
pub struct Game {
    pub pids: Vec<u32>,
    pub running: bool,
}

impl Game {
    pub fn look() -> Self {
        let mut pids = Vec::new();
        let mut starters = Vec::new();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap != INVALID_HANDLE_VALUE {
                let mut e: PROCESSENTRY32W = mem::zeroed();
                e.dwSize = mem::size_of::<PROCESSENTRY32W>() as u32;
                let mut more = Process32FirstW(snap, &mut e) != 0;
                while more {
                    let end = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
                    let name = String::from_utf16_lossy(&e.szExeFile[..end]);
                    if name.eq_ignore_ascii_case(GAME_EXE) {
                        pids.push(e.th32ProcessID);
                    } else if name.eq_ignore_ascii_case(STARTER_EXE) {
                        starters.push(e.th32ProcessID);
                    }
                    more = Process32NextW(snap, &mut e) != 0;
                }
                CloseHandle(snap);
            }
        }
        // The starter runs before the game, so the resolution is ready when the game window opens.
        // Other games use a starter with the same name, that is why its folder is checked.
        let running = !pids.is_empty() || starters.into_iter().any(is_our_starter);
        Self { pids, running }
    }
}

fn is_our_starter(pid: u32) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0;
        CloseHandle(h);
        ok && String::from_utf16_lossy(&buf[..len as usize]).to_lowercase().contains(GAME_FOLDER)
    }
}

pub fn foreground_pid() -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid
}

pub fn launch() {
    let (open, url) = (wide("open"), wide(STEAM_URL));
    unsafe { ShellExecuteW(ptr::null_mut(), open.as_ptr(), url.as_ptr(), ptr::null(), ptr::null(), SW_SHOWNORMAL) };
}
