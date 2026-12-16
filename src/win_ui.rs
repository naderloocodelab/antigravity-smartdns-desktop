//! Native Windows Desktop Control Center (Win32 GUI — Zero Web Browser / Zero Local HTTP Server).
//! Uses lock-free / non-reentrant state handles (no RefCell across Win32 calls),
//! DPI-scaled Tahoma/Consolas ClearType typography, modern flat owner-drawn controls,
//! true Persian RTL / English LTR switching, and full explanations for every option.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HMENU = *mut c_void;
type HFONT = *mut c_void;
type HBRUSH = *mut c_void;
type HPEN = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HDC = *mut c_void;
type HGLOBAL = *mut c_void;

type WndProc = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
const WS_OVERLAPPEDWINDOW: u32 =
    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_CLIPCHILDREN: u32 = 0x0200_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_HSCROLL: u32 = 0x0010_0000;
const WS_TABSTOP: u32 = 0x0001_0000;

const WS_EX_APPWINDOW: u32 = 0x0004_0000;
const WS_EX_RIGHT: u32 = 0x0000_1000;
const WS_EX_RTLREADING: u32 = 0x0000_2000;

const BS_OWNERDRAW: u32 = 0x0000_000B;
const SS_LEFT: u32 = 0x0000_0000;
const SS_RIGHT: u32 = 0x0000_0002;
const SS_NOTIFY: u32 = 0x0100;

const LBS_NOTIFY: u32 = 0x0001;
const LBS_OWNERDRAWFIXED: u32 = 0x0010;
const LBS_HASSTRINGS: u32 = 0x0040;
const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;

const ES_LEFT: u32 = 0x0000;
const ES_RIGHT: u32 = 0x0002;
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_AUTOHSCROLL: u32 = 0x0080;
const ES_READONLY: u32 = 0x0800;

const CS_HREDRAW: u32 = 0x0002;
const CS_VREDRAW: u32 = 0x0001;

const CW_USEDEFAULT: i32 = i32::MIN;
const SW_SHOWNORMAL: i32 = 1;

const WM_CREATE: u32 = 0x0001;
const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000F;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_DRAWITEM: u32 = 0x002B;
const WM_MEASUREITEM: u32 = 0x002C;
const WM_SETFONT: u32 = 0x0030;
const WM_COMMAND: u32 = 0x0111;
const WM_CTLCOLOREDIT: u32 = 0x0133;
const WM_CTLCOLORLISTBOX: u32 = 0x0134;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_APP_CMD_DONE: u32 = 0x8001;

const LB_ADDSTRING: u32 = 0x0180;
const LB_RESETCONTENT: u32 = 0x0184;
const LB_SETCURSEL: u32 = 0x0186;
const LB_GETCURSEL: u32 = 0x0188;
const LB_SETITEMHEIGHT: u32 = 0x01A0;
const LBN_SELCHANGE: u16 = 1;
const LBN_DBLCLK: u16 = 2;

const EM_SETSEL: u32 = 0x00B1;
const EM_SCROLLCARET: u32 = 0x00B7;
const EM_LIMITTEXT: u32 = 0x00C5;
const EM_SETMARGINS: u32 = 0x00D3;
const EC_LEFTMARGIN: usize = 0x0001;
const EC_RIGHTMARGIN: usize = 0x0002;

const GMEM_MOVEABLE: u32 = 0x0002;
const CF_UNICODETEXT: u32 = 13;

const ICC_STANDARD_CLASSES: u32 = 0x0000_4000;
const ICC_WIN95_CLASSES: u32 = 0x0000_00FF;

const FW_NORMAL: i32 = 400;
const FW_BOLD: i32 = 700;
const DEFAULT_CHARSET: u32 = 1;
const OUT_DEFAULT_PRECIS: u32 = 0;
const CLIP_DEFAULT_PRECIS: u32 = 0;
const CLEARTYPE_QUALITY: u32 = 5;
const DEFAULT_PITCH: u32 = 0;

const LOGPIXELSY: i32 = 90;
const PS_SOLID: i32 = 0;
const TRANSPARENT: i32 = 1;

const DT_LEFT: u32 = 0x0000;
const DT_CENTER: u32 = 0x0001;
const DT_RIGHT: u32 = 0x0002;
const DT_VCENTER: u32 = 0x0004;
const DT_WORDBREAK: u32 = 0x0010;
const DT_SINGLELINE: u32 = 0x0020;
const DT_END_ELLIPSIS: u32 = 0x0000_8000;
const DT_RTLREADING: u32 = 0x0002_0000;

const ODS_SELECTED: u32 = 0x0001;
const ODS_DISABLED: u32 = 0x0004;

const IDC_ARROW: *const u16 = 32512 as *const u16;
const IDI_APPLICATION: *const u16 = 32512 as *const u16;

const ID_HEADER_TITLE: usize = 101;
const ID_HEADER_SUB: usize = 102;
const ID_BTN_REFRESH: usize = 103;
const ID_BTN_LANG: usize = 104;
const ID_BTN_EXIT: usize = 105;
const ID_LIST_LABEL: usize = 106;
const ID_LIST_OPTIONS: usize = 107;
const ID_GUIDE_TITLE: usize = 108;
const ID_GUIDE_EDIT: usize = 109;
const ID_BTN_RUN_SELECTED: usize = 110;
const ID_BTN_QUICK_UNLOCK: usize = 111;
const ID_BTN_QUICK_ROLLBACK: usize = 112;
const ID_OUT_LABEL: usize = 113;
const ID_STATUS_BADGE: usize = 114;
const ID_BTN_COPY: usize = 115;
const ID_BTN_CLEAR: usize = 116;
const ID_OUT_EDIT: usize = 117;

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct MinMaxInfo {
    pt_reserved: Point,
    pt_max_size: Point,
    pt_max_position: Point,
    pt_min_track_size: Point,
    pt_max_track_size: Point,
}

#[repr(C)]
struct WndClassExW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: WndProc,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}

#[repr(C)]
struct Msg {
    hwnd: HWND,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: Point,
}

#[repr(C)]
struct InitCommonControlsEx {
    dw_size: u32,
    dw_icc: u32,
}

#[repr(C)]
struct PaintStruct {
    hdc: HDC,
    f_erase: i32,
    rc_paint: Rect,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct MeasureItemStruct {
    ctl_type: u32,
    ctl_id: u32,
    item_id: u32,
    item_width: u32,
    item_height: u32,
    item_data: usize,
}

#[repr(C)]
struct DrawItemStruct {
    ctl_type: u32,
    ctl_id: u32,
    item_id: u32,
    item_action: u32,
    item_state: u32,
    hwnd_item: HWND,
    h_dc: HDC,
    rc_item: Rect,
    item_data: usize,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    fn FreeConsole() -> i32;
    fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> HGLOBAL;
    fn GlobalLock(h_mem: HGLOBAL) -> *mut c_void;
    fn GlobalUnlock(h_mem: HGLOBAL) -> i32;
    fn GlobalFree(h_mem: HGLOBAL) -> HGLOBAL;
}

#[link(name = "comctl32")]
extern "system" {
    fn InitCommonControlsEx(picce: *const InitCommonControlsEx) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn GetDeviceCaps(hdc: HDC, index: i32) -> i32;
    fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: u32,
        b_underline: u32,
        b_strike_out: u32,
        i_char_set: u32,
        i_out_precision: u32,
        i_clip_precision: u32,
        i_quality: u32,
        i_pitch_and_family: u32,
        psz_face_name: *const u16,
    ) -> HFONT;
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn CreatePen(i_style: i32, c_width: i32, color: u32) -> HPEN;
    fn SelectObject(hdc: HDC, h: *mut c_void) -> *mut c_void;
    fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, width: i32, height: i32) -> i32;
    fn DeleteObject(ho: *mut c_void) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn SetBkColor(hdc: HDC, color: u32) -> u32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn GetDC(h_wnd: HWND) -> HDC;
    fn ReleaseDC(h_wnd: HWND, h_dc: HDC) -> i32;
    fn RegisterClassExW(lpwcx: *const WndClassExW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn DestroyWindow(h_wnd: HWND) -> i32;
    fn PostQuitMessage(n_exit_code: i32);
    fn GetMessageW(lp_msg: *mut Msg, h_wnd: HWND, w_msg_filter_min: u32, w_msg_filter_max: u32) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    fn PostMessageW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> i32;
    fn SendMessageW(h_wnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> i32;
    fn UpdateWindow(h_wnd: HWND) -> i32;
    fn GetClientRect(h_wnd: HWND, lp_rect: *mut Rect) -> i32;
    fn MoveWindow(
        h_wnd: HWND,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        b_repaint: i32,
    ) -> i32;
    fn InvalidateRect(h_wnd: HWND, lp_rect: *const Rect, b_erase: i32) -> i32;
    fn BeginPaint(h_wnd: HWND, lp_paint: *mut PaintStruct) -> HDC;
    fn EndPaint(h_wnd: HWND, lp_paint: *const PaintStruct) -> i32;
    fn FillRect(h_dc: HDC, lprc: *const Rect, hbr: HBRUSH) -> i32;
    fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut Rect, format: u32) -> i32;
    fn SetWindowTextW(h_wnd: HWND, lp_string: *const u16) -> i32;
    fn EnableWindow(h_wnd: HWND, b_enable: i32) -> i32;
    fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
    fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    fn OpenClipboard(h_wnd_new_owner: HWND) -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(u_format: u32, h_mem: HGLOBAL) -> HGLOBAL;
    fn CloseClipboard() -> i32;
}

const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

// Unified modern Windows 11 Slate + Emerald color palette
const CLR_CANVAS: u32 = rgb(238, 242, 247);
const CLR_CARD: u32 = rgb(255, 255, 255);
const CLR_CARD_BORDER: u32 = rgb(208, 215, 226);
const CLR_OUT_BG: u32 = rgb(248, 250, 252);
const CLR_INK: u32 = rgb(15, 23, 42);
const CLR_MUTED: u32 = rgb(71, 85, 105);
const CLR_EMERALD: u32 = rgb(5, 150, 105);
const CLR_EMERALD_DARK: u32 = rgb(4, 120, 87);
const CLR_EMERALD_SOFT: u32 = rgb(236, 253, 245);
const CLR_EMERALD_INK: u32 = rgb(6, 95, 70);
const CLR_TEAL: u32 = rgb(13, 148, 136);
const CLR_TEAL_DARK: u32 = rgb(15, 118, 110);
const CLR_DANGER_BG: u32 = rgb(254, 242, 242);
const CLR_DANGER_BORDER: u32 = rgb(252, 165, 165);
const CLR_DANGER_INK: u32 = rgb(185, 28, 28);
const CLR_BTN_SEC_BG: u32 = rgb(255, 255, 255);
const CLR_BTN_SEC_PRESSED: u32 = rgb(241, 245, 249);
const CLR_DISABLED_BG: u32 = rgb(203, 213, 225);
const CLR_DISABLED_INK: u32 = rgb(100, 116, 139);
const CLR_DIVIDER: u32 = rgb(241, 245, 249);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn to_crlf(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 32);
    let mut prev_cr = false;
    for ch in s.chars() {
        if ch == '\n' && !prev_cr {
            out.push_str("\r\n");
        } else {
            out.push(ch);
        }
        prev_cr = ch == '\r';
    }
    out
}

fn strip_ansi_codes(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if matches!(chars.peek(), Some('[')) {
                chars.next();
                for ch in chars.by_ref() {
                    if ch.is_ascii_alphabetic() {
                        break;
                    }
                }
                continue;
            }
        }
        out.push(c);
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UiLang {
    Fa,
    En,
}

struct OptionSpec {
    cmd: &'static str,
    is_info_only: bool,
    list_fa: &'static str,
    list_en: &'static str,
    title_fa: &'static str,
    title_en: &'static str,
    guide_fa: &'static str,
    guide_en: &'static str,
}

const OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        cmd: "status",
        is_info_only: false,
        list_fa: "۱. بررسی وضعیت سیستم",
        list_en: "1. Check System Status",
        title_fa: "وضعیت فعلی سیستم، سرویس اسمارت‌دی‌ان‌اس و فایل‌های برنامه",
        title_en: "Current System Status, SmartDNS Service & App Files",
        guide_fa: "۱) این گزینه چیست؟\n\
یک بررسی فقط خواندنی است که وضعیت فعلی تمام بخش‌های برنامه را در لحظه نشان می‌دهد.\n\n\
۲) چه ربطی به برنامه و اتصال شما دارد؟\n\
برای کارکرد درست هوش مصنوعی گوگل، هم فایل‌های برنامه و هم مسیریابی دی‌ان‌اس باید هماهنگ باشند. این بخش دقیق نشان می‌دهد کدام قسمت آماده است و کدام قسمت نیاز به تنظیم دارد.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• هیچ فایلی تغییر نمی‌کند و هیچ تنظیمی دستکاری نمی‌شود.\n\
• وضعیت سرویس پس‌زمینه روی پورت محلی و قوانین مسیریابی ویندوز خوانده می‌شود.\n\
• وضعیت فایل‌های نصب‌شده برنامه اصلی، سرور زبان و ابزار خط فرمان بررسی می‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
پیش و پس از فعال‌سازی یا بازگشت ایمن، یا هر زمان که بخواهید مطمئن شوید سرویس فعال است.",
        guide_en: "1) What Is This?\n\
A strictly read-only inspection showing the live state of every component on your PC.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
Both Antigravity's application endpoints and Windows SmartDNS routing must work together. This shows exactly what is active, patched, or needs setup.\n\n\
3) What Happens When Executed?\n\
• Zero files or system settings are modified.\n\
• Checks the local SmartDNS relay (127.0.0.1:53) and Windows NRPT rules.\n\
• Scans Antigravity IDE, Language Server, and agy CLI patch state.\n\n\
4) When to Use It?\n\
Before or after enabling/rolling back, or anytime to verify live status.",
    },
    OptionSpec {
        cmd: "unlock",
        is_info_only: false,
        list_fa: "۲. فعال‌سازی کامل هوشمند",
        list_en: "2. Full Activation (All-in-One)",
        title_fa: "فعال‌سازی کامل: تنظیم فایل‌های برنامه + راه‌اندازی مسیریابی هوشمند",
        title_en: "Full Activation: Patch App Files + Configure SmartDNS",
        guide_fa: "۱) این گزینه چیست؟\n\
گزینه اصلی و کامل برنامه است که هر دو بخش تنظیم فایل‌های نرم‌افزار و راه‌اندازی مسیریابی هوشمند شبکه را با هم انجام می‌دهد.\n\n\
۲) چه ربطی به برنامه و اتصال شما دارد؟\n\
برنامه برای اتصال پایدار بدون نیاز به وی‌پی‌ان سراسری، هم به اصلاح مسیرهای داخلی فایل‌هایش و هم به هدایت دامنه‌های هوش مصنوعی از طریق رله محلی نیاز دارد.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• ابتدا وجود تداخل با وی‌پی‌ان‌های سیستمی بررسی می‌شود.\n\
• از فایل‌های اصلی برنامه نسخه پشتیبان مطمئن ذخیره شده و سپس وصله اعمال و کش پاک می‌شود.\n\
• سریع‌ترین سرورهای دی‌ان‌اس امن تست می‌شوند، رله محلی روی کامپیوتر اجرا شده و قوانین مسیریابی ویندوز فقط برای دامنه‌های هدف ثبت می‌گردند.\n\n\
۴) پیش‌نیاز و ارتباط با سایر گزینه‌ها:\n\
• پیش از اجرا حتماً پنجره برنامه اصلی را ببندید تا فایل‌ها قفل نباشند.\n\
• این گزینه با گزینه بازگشت ایمن کاملاً قابل برگرداندن است.",
        guide_en: "1) What Is This?\n\
The main all-in-one activation performing both Application File Patching and SmartDNS Split-Routing.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
To reach Google AI & Gemini endpoints without a system-wide VPN, both local client endpoints and AI domain DNS resolution must be coordinated.\n\n\
3) What Happens When Executed?\n\
• Checks for conflicting TUN-mode VPNs.\n\
• Backs up Antigravity IDE, Language Server, and agy CLI before patching and clearing IDE V8 cache.\n\
• Ranks fast DoH resolvers, starts the local 127.0.0.1:53 relay, and registers Windows NRPT rules only for AI domains.\n\n\
4) Prerequisites:\n\
• Close Antigravity first so files are not locked. Fully reversible via Safe Rollback.",
    },
    OptionSpec {
        cmd: "patch-files",
        is_info_only: false,
        list_fa: "۳. فقط وصله فایل‌های برنامه",
        list_en: "3. Patch App Files Only",
        title_fa: "آماده‌سازی فایل‌های برنامه بدون تغییر در دی‌ان‌اس ویندوز",
        title_en: "Patch Antigravity Files Only (No DNS Changes)",
        guide_fa: "۱) این گزینه چیست؟\n\
فقط فایل‌های اجرایی و داخلی نرم‌افزار را روی دیسک آماده می‌کند و هیچ تغییری در تنظیمات شبکه ویندوز نمی‌دهد.\n\n\
۲) چه ربطی به برنامه و اتصال شما دارد؟\n\
هر بار که برنامه اصلی به‌روزرسانی می‌شود، فایل‌های جدید جایگزین قبلی‌ها می‌شوند در حالی که سرویس شبکه ممکن است هنوز فعال باشد.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• مسیرهای نصب برنامه اصلی، سرور زبان و ابزار خط فرمان شناسایی می‌شوند.\n\
• برای هر فایل ابتدا نسخه پشتیبان گرفته شده و سپس وصله و پاک‌سازی کش انجام می‌شود.\n\
• هیچ تغییری در قوانین شبکه ویندوز یا سرویس دی‌ان‌اس ایجاد نمی‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
بلافاصله بعد از آپدیت شدن برنامه اصلی، یا وقتی از دی‌ان‌اس جداگانه‌ای استفاده می‌کنید.",
        guide_en: "1) What Is This?\n\
Patches only the installed Antigravity application files on disk without changing Windows DNS.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
When Antigravity updates, new files overwrite prior patches even if your SmartDNS service is still running.\n\n\
3) What Happens When Executed?\n\
• Detects Antigravity IDE, Language Server, and agy CLI.\n\
• Creates verified backups, applies patches, and clears V8 cache.\n\
• Leaves Windows NRPT, hosts, and DNS relay untouched.\n\n\
4) When to Use It?\n\
Right after Antigravity updates itself. Close Antigravity before running.",
    },
    OptionSpec {
        cmd: "dns",
        is_info_only: false,
        list_fa: "۴. فقط تنظیم مسیریابی شبکه",
        list_en: "4. Configure SmartDNS Only",
        title_fa: "تنظیم رله محلی و قوانین مسیریابی دامنه‌ای ویندوز بدون تغییر فایل‌ها",
        title_en: "Configure Local SmartDNS Relay & Windows NRPT Only",
        guide_fa: "۱) این گزینه چیست؟\n\
بخش شبکه برنامه است که فقط سرویس رله محلی و قوانین مسیریابی دامنه‌ای ویندوز را تنظیم و فعال می‌کند.\n\n\
۲) چه ربطی به برنامه و اتصال شما دارد؟\n\
باعث می‌شود فقط درخواست‌های مربوط به دامنه‌های هوش مصنوعی گوگل از رله محلی عبور کنند و سرعت سایر سایت‌های عادی و داخلی دست‌نخورده بماند.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• سرورهای دی‌ان‌اس رمزنگاری‌شده تست و رتبه‌بندی می‌شوند.\n\
• سرویس رله محلی روی سیستم نصب یا راه‌اندازی می‌شود.\n\
• قوانین مسیریابی فقط برای دامنه‌های هدف در ویندوز ثبت می‌شوند و به فایل‌های برنامه دست زده نمی‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
وقتی اینترنت یا مودم شما تغییر کرده یا سرویس شبکه متوقف شده است.",
        guide_en: "1) What Is This?\n\
Configures only the network layer: local SmartDNS/DoH relay and Windows NRPT split-DNS rules.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
Routes only Google AI & Gemini domains through the local forwarder while leaving all other internet traffic untouched.\n\n\
3) What Happens When Executed?\n\
• Probes and ranks DoH resolvers.\n\
• Starts the local DNS relay on 127.0.0.1:53 and applies Windows NRPT rules.\n\
• Does NOT modify Antigravity application files.\n\n\
4) When to Use It?\n\
When changing networks/ISPs or repairing DNS routing.",
    },
    OptionSpec {
        cmd: "tune",
        is_info_only: false,
        list_fa: "۵. بهینه‌سازی شبکه ویندوز",
        list_en: "5. Optimize Windows TCP Stack",
        title_fa: "بهینه‌سازی پارامترهای شبکه ویندوز با ذخیره نسخه پشتیبان",
        title_en: "Optimize Windows TCP Stack (With Backup Snapshot)",
        guide_fa: "۱) این گزینه چیست؟\n\
تنظیمات سطح سیستم‌عامل شبکه ویندوز را برای پایداری بیشتر جریان‌های طولانی پاسخ‌دهی هوش مصنوعی بهینه می‌کند.\n\n\
۲) چه ربطی به برنامه و اتصال شما دارد؟\n\
پاسخ‌های مدل‌های هوش مصنوعی در جریان‌های مداوم ارسال می‌شوند و تنظیمات محدود شبکه در ویندوز می‌تواند باعث قطعی وسط پاسخ یا کندی شود.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• ابتدا تمام مقادیر فعلی شبکه ویندوز در یک فایل پشتیبان ذخیره می‌شوند.\n\
• تنظیمات بهینه اعمال و بلافاصله صحت ثبت آن‌ها تایید می‌شود.\n\
• در صورت اجرای بازگشت ایمن، همه مقادیر به حالت قبل برمی‌گردند.\n\n\
۴) چه زمانی استفاده کنید؟\n\
اگر با وجود فعال بودن اتصال، پاسخ‌ها در میانه کار قطع می‌شوند یا سرعت پایین است.",
        guide_en: "1) What Is This?\n\
Tunes Windows OS TCP stack parameters for smoother long-lived streaming connections.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
AI streaming responses use persistent HTTP/2 & TLS sockets; conservative TCP window settings can cause mid-stream stalls.\n\n\
3) What Happens When Executed?\n\
• Saves a snapshot of current Windows TCP settings first.\n\
• Applies optimized values and verifies them.\n\
• Automatically restored when running Safe Rollback.\n\n\
4) When to Use It?\n\
If responses stall mid-stream despite a working DNS connection.",
    },
    OptionSpec {
        cmd: "diagnostics",
        is_info_only: false,
        list_fa: "۶. تست اتصال و عیب‌یابی",
        list_en: "6. Run Connection Diagnostics",
        title_fa: "آزمایش زنده دی‌ان‌اس، گواهی امنیتی و دسترسی به سرورهای گوگل",
        title_en: "Live Diagnostics: DNS, TLS & Google AI Endpoints",
        guide_fa: "۱) این گزینه چیست؟\n\
یک آزمایش کامل اتصال شبکه که دسترسی واقعی سیستم به سرورهای گوگل و سلامت رله محلی را بررسی می‌کند.\n\n\
۲) چه ربطی به برنامه و اتصال شما دارد؟\n\
مشخص می‌کند مشکل از اینترنت است، پورت ۵۳ توسط برنامه دیگری اشغال شده، یا گواهی امنیتی دچار خطا شده است.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• هیچ تغییری روی سیستم اعمال نمی‌شود و کاملاً فقط خواندنی است.\n\
• دسترسی به سرورهای جمنای، وضعیت پورت ۵۳، تداخل احتمالی برنامه‌های دیگر و وضعیت آخرین اجرای مدل تست می‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
هر زمان که خطای اتصال می‌بینید و می‌خواهید دقیقاً ریشه مشکل را پیدا کنید.",
        guide_en: "1) What Is This?\n\
A live read-only network probe testing DNS, TLS certificates, port 53, and endpoint reachability.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
Pinpoints whether failures come from port 53 conflicts, TLS errors, stale hosts entries, or upstream blocks.\n\n\
3) What Happens When Executed?\n\
• Zero system changes.\n\
• Probes gemini.google.com, aistudio.google.com, local relay health, NRPT, hosts, and port 53.\n\n\
4) When to Use It?\n\
Whenever Antigravity fails to connect and you need to identify the failing layer.",
    },
    OptionSpec {
        cmd: "doctor-fix",
        is_info_only: false,
        list_fa: "۷. عیب‌یاب و تعمیر خودکار",
        list_en: "7. Auto-Doctor & Safe Repair",
        title_fa: "تحلیل خودکار خطاها و اجرای تعمیرات ایمن همراه با پشتیبان‌گیری",
        title_en: "Auto-Doctor: Audit & Apply Safe Automated Fixes",
        guide_fa: "۱) این گزینه چیست؟\n\
موتور هوشمند عیب‌یابی که ایرادهای پیکربندی یا فایل‌های قدیمی باقی‌مانده را پیدا کرده و با پشتیبان‌گیری اصلاح می‌کند.\n\n\
۲) چه ربطی به برنامه و اتصال شما دارد؟\n\
گاهی به دلیل قطع ناگهانی سیستم یا باقی ماندن تنظیمات نسخه‌های قدیمی، تداخل ایجاد می‌شود و این ابزار به‌صورت خودکار آن‌ها را تمیز می‌کند.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• وضعیت سرویس‌ها، فایل میزبان‌ها، مسیرهای دستی و فایل‌های برنامه تحلیل می‌شوند.\n\
• پیش از هر اصلاح، نسخه پشتیبان گرفته شده و خطاهای قابل تعمیر برطرف می‌شوند.\n\n\
۴) چه زمانی استفاده کنید؟\n\
وقتی قبلاً برنامه کار می‌کرده اما ناگهان دچار اختلال شده است.",
        guide_en: "1) What Is This?\n\
An automated diagnostic and repair engine that resolves configuration conflicts safely.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
Cleans up leftover hosts blocks, invalid manual paths, or broken half-applied configs.\n\n\
3) What Happens When Executed?\n\
• Audits service state, hosts entries, install targets, and saved paths.\n\
• Backs up affected files and runs safe automated repairs (--fix).\n\n\
4) When to Use It?\n\
When connections stop working unexpectedly or Diagnostics flags conflicts.",
    },
    OptionSpec {
        cmd: "report",
        is_info_only: false,
        list_fa: "۸. ذخیره گزارش عیب‌یابی",
        list_en: "8. Export Diagnostics Report",
        title_fa: "ذخیره فایل گزارش فنی محلی بدون ذخیره اطلاعات شخصی یا توکن",
        title_en: "Export Privacy-Safe Local JSON Diagnostic Report",
        guide_fa: "۱) این گزینه چیست؟\n\
گزارش فنی کامل از وضعیت شبکه و سرویس‌ها را در یک فایل محلی روی کامپیوتر شما ذخیره می‌کند.\n\n\
۲) چه ربطی به حریم خصوصی شما دارد؟\n\
هیچ متن گفتگویی، رمز عبور یا توکن احراز هویتی در این گزارش ذخیره نمی‌شود.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• تغییری در شبکه یا فایل‌های برنامه نمی‌دهد.\n\
• فایل گزارش ساخته شده و مسیر دقیق آن در کادر خروجی پایین نمایش داده می‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
برای بررسی فنی عمیق‌تر یا اشتراک‌گذاری گزارش خطا بدون افشای اطلاعات محرمانه.",
        guide_en: "1) What Is This?\n\
Saves a structured local JSON diagnostic report of network and service health.\n\n\
2) How Does It Protect Privacy?\n\
Chat contents, passwords, and auth tokens are NEVER included.\n\n\
3) What Happens When Executed?\n\
• Makes zero system changes.\n\
• Writes a local JSON file and prints its exact path below.\n\n\
4) When to Use It?\n\
When you need a shareable technical snapshot to debug an issue.",
    },
    OptionSpec {
        cmd: "rollback",
        is_info_only: false,
        list_fa: "۹. غیرفعال‌سازی و بازگشت ایمن",
        list_en: "9. Disable & Safe Rollback",
        title_fa: "بازگرداندن کامل فایل‌ها، سرویس شبکه و تنظیمات ویندوز به حالت اولیه",
        title_en: "Full Safe Rollback: Restore Files, DNS & TCP",
        guide_fa: "۱) این گزینه چیست؟\n\
تمام تغییرات اعمال‌شده توسط برنامه را به‌طور کامل و تمیز به حالت اولیه قبل از نصب برمی‌گرداند.\n\n\
۲) چه ربطی به سیستم شما دارد؟\n\
تضمین می‌کند هیچ سرویس پس‌زمینه، قانون دی‌ان‌اس یا فایل تغییریافته‌ای روی ویندوز باقی نماند.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• فایل‌های اصلی برنامه از نسخه پشتیبان بازگردانی می‌شوند.\n\
• قوانین مسیریابی و ورودی‌های ایجادشده در فایل میزبان‌ها حذف می‌شوند.\n\
• سرویس رله محلی متوقف و پاک شده و تنظیمات شبکه ویندوز به حالت اول برمی‌گردند.\n\n\
۴) چه زمانی استفاده کنید؟\n\
پیش از حذف برنامه یا زمانی که بخواهید به حالت عادی سیستم برگردید. پیش از اجرا برنامه اصلی را ببندید.",
        guide_en: "1) What Is This?\n\
Cleanly reverts every change made by this utility and restores your PC to its original state.\n\n\
2) How Does It Relate to Your System?\n\
Leaves zero leftover DNS rules, background services, or patched files.\n\n\
3) What Happens When Executed?\n\
• Restores original Antigravity files from backups (close Antigravity first).\n\
• Removes NRPT rules and owned hosts entries.\n\
• Stops & removes the SmartDNS service and restores Windows TCP settings.\n\n\
4) When to Use It?\n\
Anytime you want to completely disable the tool or before uninstalling.",
    },
    OptionSpec {
        cmd: "guide",
        is_info_only: true,
        list_fa: "۱۰. راهنمای ۳ خطای حساب گوگل",
        list_en: "10. Guide: 3 Google Account Errors",
        title_fa: "توضیح ۳ خطای حساب کاربری گوگل که ارتباطی به شبکه ندارند",
        title_en: "3 Google Account Errors (Not Network Issues)",
        guide_fa: "۱) این بخش چیست؟\n\
راهنمای تشخیص خطاهایی است که حتی پس از اتصال موفق شبکه ممکن است از سمت حساب گوگل ببینید.\n\n\
۲) چه ربطی به این برنامه دارد؟\n\
اگر هر یک از این پیام‌ها را ببینید، یعنی اتصال شبکه با موفقیت برقرار شده و محدودیت فقط روی حساب گوگل واردشده است:\n\n\
۳) سه خطای رایج حساب گوگل:\n\
• خطای نبود مجوز یا اشتراک معتبر (#3501 / SUBSCRIPTION_REQUIRED):\n\
  حساب گوگل شما مجوز فعال برای محصول ندارد. اشتراک را بررسی کنید یا با حساب دیگری وارد شوید.\n\n\
• خطای نیاز به احراز هویت یا عدم صلاحیت (Verification Required):\n\
  گوگل برای این حساب تأیید هویت خواسته یا آن را محدود کرده است. حساب را تأیید یا تعویض کنید.\n\n\
• خطای اتمام سهمیه (Quota exceeded / Rate limit):\n\
  سهمیه درخواست مدل انتخاب‌شده تمام شده است. منتظر بازنشانی بمانید یا مدل دیگری انتخاب کنید.",
        guide_en: "1) What Is This?\n\
Reference guide for account-level errors returned directly by Google.\n\n\
2) How Does It Relate to This App?\n\
Seeing any of these errors means your network connection is ALREADY working — Google restricted the signed-in account:\n\n\
3) The 3 Google Account Errors:\n\
• #3501 / You do not have a valid license / SUBSCRIPTION_REQUIRED:\n\
  Account has no active product license. Check subscription or sign in with another Google account.\n\n\
• Verification Required / not eligible:\n\
  Google requires account verification or restricted this account. Verify or switch accounts.\n\n\
• Quota exceeded / Rate limit:\n\
  Model quota reached. Wait for reset or pick another model.",
    },
];

struct CommandResult {
    command: String,
    ok: bool,
    exit_code: i32,
    output: String,
}

#[derive(Clone, Copy)]
struct UiHandles {
    dpi: i32,
    hwnd: usize,
    h_header_title: usize,
    h_header_sub: usize,
    h_btn_refresh: usize,
    h_btn_lang: usize,
    h_btn_exit: usize,
    h_list_label: usize,
    h_list_options: usize,
    h_guide_title: usize,
    h_btn_run_selected: usize,
    h_btn_quick_unlock: usize,
    h_btn_quick_rollback: usize,
    h_out_label: usize,
    h_status_badge: usize,
    h_btn_copy: usize,
    h_btn_clear: usize,
    h_out_edit: usize,
    font_title: usize,
    font_bold: usize,
    font_ui: usize,
    font_mono: usize,
    brush_canvas: usize,
    brush_card: usize,
    brush_out: usize,
    brush_emerald: usize,
    brush_emerald_dark: usize,
    brush_emerald_soft: usize,
    brush_teal: usize,
    brush_teal_dark: usize,
    brush_danger_bg: usize,
    brush_sec_pressed: usize,
    brush_disabled: usize,
    pen_border: usize,
    pen_danger: usize,
    pen_divider: usize,
}

static UI_HANDLES: OnceLock<UiHandles> = OnceLock::new();

thread_local! {
    static UI_LANG: Cell<UiLang> = const { Cell::new(UiLang::Fa) };
    static UI_SELECTED: Cell<usize> = const { Cell::new(0) };
    static UI_BUSY: Cell<bool> = const { Cell::new(false) };
    static UI_GUIDE_EDIT: Cell<usize> = const { Cell::new(0) };
    static UI_OUT_CARD_RECT: Cell<Rect> = const { Cell::new(Rect { left: 0, top: 0, right: 0, bottom: 0 }) };
    static UI_GUIDE_CARD_RECT: Cell<Rect> = const { Cell::new(Rect { left: 0, top: 0, right: 0, bottom: 0 }) };
    static UI_LIST_CARD_RECT: Cell<Rect> = const { Cell::new(Rect { left: 0, top: 0, right: 0, bottom: 0 }) };
    static UI_HEADER_RECT: Cell<Rect> = const { Cell::new(Rect { left: 0, top: 0, right: 0, bottom: 0 }) };
    static UI_LAST_OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn s(px: i32, dpi: i32) -> i32 {
    (px * dpi + 48) / 96
}

fn set_win_text(hwnd: HWND, text: &str) {
    let w = wide(&to_crlf(text));
    unsafe {
        SetWindowTextW(hwnd, w.as_ptr());
    }
}

fn create_font(px_96: i32, dpi: i32, weight: i32, face: &str) -> HFONT {
    let scaled = -s(px_96, dpi);
    let w = wide(face);
    unsafe {
        CreateFontW(
            scaled,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH,
            w.as_ptr(),
        )
    }
}

fn set_font(hwnd: HWND, font: HFONT) {
    unsafe {
        SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
    }
}

fn apply_margins(hwnd: HWND, px: usize) {
    let lparam = ((px & 0xFFFF) | ((px & 0xFFFF) << 16)) as isize;
    unsafe {
        SendMessageW(hwnd, EM_SETMARGINS, EC_LEFTMARGIN | EC_RIGHTMARGIN, lparam);
    }
}

fn copy_text_to_clipboard(hwnd: HWND, text: &str) {
    let utf16 = wide(&to_crlf(text));
    let bytes = utf16.len() * std::mem::size_of::<u16>();
    unsafe {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if hmem.is_null() {
            return;
        }
        let ptr = GlobalLock(hmem) as *mut u16;
        if ptr.is_null() {
            GlobalFree(hmem);
            return;
        }
        std::ptr::copy_nonoverlapping(utf16.as_ptr(), ptr, utf16.len());
        GlobalUnlock(hmem);

        if OpenClipboard(hwnd) != 0 {
            EmptyClipboard();
            if SetClipboardData(CF_UNICODETEXT, hmem).is_null() {
                GlobalFree(hmem);
            }
            CloseClipboard();
        } else {
            GlobalFree(hmem);
        }
    }
}

fn create_child(
    ex_style: u32,
    class_name: &str,
    text: &str,
    style: u32,
    parent: HWND,
    id: usize,
    h_instance: HINSTANCE,
) -> HWND {
    let cls = wide(class_name);
    let txt = wide(text);
    unsafe {
        CreateWindowExW(
            ex_style,
            cls.as_ptr(),
            txt.as_ptr(),
            style,
            0,
            0,
            100,
            30,
            parent,
            id as HMENU,
            h_instance,
            null_mut(),
        )
    }
}

fn create_guide_edit(parent: HWND, lang: UiLang, font: HFONT, dpi: i32) -> HWND {
    let h_instance = unsafe { GetModuleHandleW(null()) };
    let (ex_style, align) = match lang {
        UiLang::Fa => (WS_EX_RTLREADING | WS_EX_RIGHT, ES_RIGHT),
        UiLang::En => (0, ES_LEFT),
    };
    let h = create_child(
        ex_style,
        "EDIT",
        "",
        WS_CHILD | WS_VISIBLE | WS_VSCROLL | align | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
        parent,
        ID_GUIDE_EDIT,
        h_instance,
    );
    set_font(h, font);
    unsafe {
        SendMessageW(h, EM_LIMITTEXT, 0, 0);
    }
    apply_margins(h, s(10, dpi) as usize);
    h
}

fn layout_controls(h: &UiHandles) {
    let mut rc = Rect {
        left: 0,
        top: 0,
        right: 1120,
        bottom: 760,
    };
    unsafe {
        GetClientRect(h.hwnd as HWND, &mut rc);
    }
    let w = (rc.right - rc.left).max(s(760, h.dpi));
    let height = (rc.bottom - rc.top).max(s(560, h.dpi));
    let fa = UI_LANG.with(Cell::get) == UiLang::Fa;
    let d = h.dpi;

    let pad = s(16, d);
    let card_pad = s(12, d);
    let gap = s(10, d);
    let header_h = s(68, d);

    let header_rect = Rect {
        left: pad,
        top: pad,
        right: w - pad,
        bottom: pad + header_h,
    };
    UI_HEADER_RECT.with(|c| c.set(header_rect));

    let btn_h = s(34, d);
    let btn_y = pad + (header_h - btn_h) / 2;
    let btn_exit_w = s(86, d);
    let btn_lang_w = s(134, d);
    let btn_refresh_w = s(156, d);

    unsafe {
        if fa {
            // RTL: utility buttons on left, Persian title on right
            let mut lx = pad + card_pad;
            MoveWindow(h.h_btn_exit as HWND, lx, btn_y, btn_exit_w, btn_h, 1);
            lx += btn_exit_w + s(8, d);
            MoveWindow(h.h_btn_lang as HWND, lx, btn_y, btn_lang_w, btn_h, 1);
            lx += btn_lang_w + s(8, d);
            MoveWindow(h.h_btn_refresh as HWND, lx, btn_y, btn_refresh_w, btn_h, 1);
            lx += btn_refresh_w + s(14, d);
            let title_w = (w - pad - card_pad - lx).max(s(220, d));
            MoveWindow(h.h_header_title as HWND, lx, pad + s(10, d), title_w, s(26, d), 1);
            MoveWindow(h.h_header_sub as HWND, lx, pad + s(38, d), title_w, s(22, d), 1);
        } else {
            // LTR: title on left, utility buttons on right
            let mut rx = w - pad - card_pad - btn_exit_w;
            MoveWindow(h.h_btn_exit as HWND, rx, btn_y, btn_exit_w, btn_h, 1);
            rx -= s(8, d) + btn_lang_w;
            MoveWindow(h.h_btn_lang as HWND, rx, btn_y, btn_lang_w, btn_h, 1);
            rx -= s(8, d) + btn_refresh_w;
            MoveWindow(h.h_btn_refresh as HWND, rx, btn_y, btn_refresh_w, btn_h, 1);
            let title_x = pad + card_pad;
            let title_w = (rx - s(14, d) - title_x).max(s(220, d));
            MoveWindow(h.h_header_title as HWND, title_x, pad + s(10, d), title_w, s(26, d), 1);
            MoveWindow(h.h_header_sub as HWND, title_x, pad + s(38, d), title_w, s(22, d), 1);
        }
    }

    let mid_y = pad + header_h + gap;
    let out_card_h = s(220, d);
    let mid_h = (height - mid_y - out_card_h - gap - pad).max(s(250, d));

    let list_card_w = (((w - pad * 2 - gap) as f32) * 0.31).round() as i32;
    let list_card_w = list_card_w.clamp(s(250, d), s(340, d));
    let guide_card_w = (w - pad * 2 - gap - list_card_w).max(s(360, d));

    let (list_x, guide_x) = if fa {
        (w - pad - list_card_w, pad)
    } else {
        (pad, pad + list_card_w + gap)
    };

    let list_rect = Rect {
        left: list_x,
        top: mid_y,
        right: list_x + list_card_w,
        bottom: mid_y + mid_h,
    };
    let guide_rect = Rect {
        left: guide_x,
        top: mid_y,
        right: guide_x + guide_card_w,
        bottom: mid_y + mid_h,
    };
    UI_LIST_CARD_RECT.with(|c| c.set(list_rect));
    UI_GUIDE_CARD_RECT.with(|c| c.set(guide_rect));

    let guide_edit = UI_GUIDE_EDIT.with(Cell::get) as HWND;

    unsafe {
        // List card internals
        MoveWindow(
            h.h_list_label as HWND,
            list_x + card_pad,
            mid_y + s(10, d),
            list_card_w - card_pad * 2,
            s(22, d),
            1,
        );
        MoveWindow(
            h.h_list_options as HWND,
            list_x + s(8, d),
            mid_y + s(36, d),
            list_card_w - s(16, d),
            mid_h - s(46, d),
            1,
        );

        // Guide card internals
        MoveWindow(
            h.h_guide_title as HWND,
            guide_x + card_pad,
            mid_y + s(10, d),
            guide_card_w - card_pad * 2,
            s(24, d),
            1,
        );
        let action_btn_h = s(38, d);
        let guide_edit_h = (mid_h - s(40, d) - action_btn_h - s(20, d)).max(s(120, d));
        if !guide_edit.is_null() {
            MoveWindow(
                guide_edit,
                guide_x + card_pad,
                mid_y + s(38, d),
                guide_card_w - card_pad * 2,
                guide_edit_h,
                1,
            );
        }

        let btn_row_y = mid_y + s(38, d) + guide_edit_h + s(10, d);
        let quick_w = s(142, d);
        let run_w = (guide_card_w - card_pad * 2 - quick_w * 2 - s(16, d)).max(s(160, d));
        if fa {
            MoveWindow(
                h.h_btn_quick_rollback as HWND,
                guide_x + card_pad,
                btn_row_y,
                quick_w,
                action_btn_h,
                1,
            );
            MoveWindow(
                h.h_btn_quick_unlock as HWND,
                guide_x + card_pad + quick_w + s(8, d),
                btn_row_y,
                quick_w,
                action_btn_h,
                1,
            );
            MoveWindow(
                h.h_btn_run_selected as HWND,
                guide_x + card_pad + quick_w * 2 + s(16, d),
                btn_row_y,
                run_w,
                action_btn_h,
                1,
            );
        } else {
            MoveWindow(
                h.h_btn_run_selected as HWND,
                guide_x + card_pad,
                btn_row_y,
                run_w,
                action_btn_h,
                1,
            );
            MoveWindow(
                h.h_btn_quick_unlock as HWND,
                guide_x + card_pad + run_w + s(8, d),
                btn_row_y,
                quick_w,
                action_btn_h,
                1,
            );
            MoveWindow(
                h.h_btn_quick_rollback as HWND,
                guide_x + card_pad + run_w + quick_w + s(16, d),
                btn_row_y,
                quick_w,
                action_btn_h,
                1,
            );
        }
    }

    // Bottom output card
    let out_y = mid_y + mid_h + gap;
    let out_rect = Rect {
        left: pad,
        top: out_y,
        right: w - pad,
        bottom: height - pad,
    };
    UI_OUT_CARD_RECT.with(|c| c.set(out_rect));

    let out_w = w - pad * 2;
    let actual_out_h = (height - pad - out_y).max(s(150, d));
    let copy_w = s(108, d);
    let clear_w = s(90, d);
    let badge_w = s(220, d);
    let small_btn_h = s(28, d);

    unsafe {
        if fa {
            MoveWindow(
                h.h_btn_clear as HWND,
                pad + card_pad,
                out_y + s(8, d),
                clear_w,
                small_btn_h,
                1,
            );
            MoveWindow(
                h.h_btn_copy as HWND,
                pad + card_pad + clear_w + s(8, d),
                out_y + s(8, d),
                copy_w,
                small_btn_h,
                1,
            );
            let badge_x = pad + card_pad + clear_w + copy_w + s(20, d);
            MoveWindow(
                h.h_status_badge as HWND,
                badge_x,
                out_y + s(12, d),
                badge_w,
                s(20, d),
                1,
            );
            let lbl_x = badge_x + badge_w + s(8, d);
            let lbl_w = (w - pad - card_pad - lbl_x).max(s(120, d));
            MoveWindow(h.h_out_label as HWND, lbl_x, out_y + s(12, d), lbl_w, s(20, d), 1);
        } else {
            MoveWindow(
                h.h_btn_clear as HWND,
                w - pad - card_pad - clear_w,
                out_y + s(8, d),
                clear_w,
                small_btn_h,
                1,
            );
            MoveWindow(
                h.h_btn_copy as HWND,
                w - pad - card_pad - clear_w - s(8, d) - copy_w,
                out_y + s(8, d),
                copy_w,
                small_btn_h,
                1,
            );
            let badge_x = w - pad - card_pad - clear_w - copy_w - s(20, d) - badge_w;
            MoveWindow(
                h.h_status_badge as HWND,
                badge_x,
                out_y + s(12, d),
                badge_w,
                s(20, d),
                1,
            );
            let lbl_w = (badge_x - pad - card_pad - s(8, d)).max(s(120, d));
            MoveWindow(
                h.h_out_label as HWND,
                pad + card_pad,
                out_y + s(12, d),
                lbl_w,
                s(20, d),
                1,
            );
        }

        MoveWindow(
            h.h_out_edit as HWND,
            pad + card_pad,
            out_y + s(42, d),
            out_w - card_pad * 2,
            (actual_out_h - s(52, d)).max(s(80, d)),
            1,
        );
        InvalidateRect(h.hwnd as HWND, null(), 1);
    }
}

fn populate_list(h: &UiHandles, lang: UiLang, selected_idx: usize) {
    let hlist = h.h_list_options as HWND;
    unsafe {
        SendMessageW(hlist, LB_RESETCONTENT, 0, 0);
        for opt in OPTIONS {
            let label = match lang {
                UiLang::Fa => opt.list_fa,
                UiLang::En => opt.list_en,
            };
            let w = wide(label);
            SendMessageW(hlist, LB_ADDSTRING, 0, w.as_ptr() as isize);
        }
        SendMessageW(hlist, LB_SETCURSEL, selected_idx, 0);
    }
}

fn update_selected_guide(h: &UiHandles, lang: UiLang, selected_idx: usize) {
    let opt = OPTIONS.get(selected_idx).unwrap_or(&OPTIONS[0]);
    let fa = lang == UiLang::Fa;
    set_win_text(h.h_guide_title as HWND, if fa { opt.title_fa } else { opt.title_en });
    let guide_edit = UI_GUIDE_EDIT.with(Cell::get) as HWND;
    if !guide_edit.is_null() {
        set_win_text(guide_edit, if fa { opt.guide_fa } else { opt.guide_en });
        unsafe {
            SendMessageW(guide_edit, EM_SETSEL, 0, 0);
            SendMessageW(guide_edit, EM_SCROLLCARET, 0, 0);
        }
    }
    set_win_text(
        h.h_btn_run_selected as HWND,
        if opt.is_info_only {
            if fa {
                "نمایش راهنما در خروجی"
            } else {
                "Show Guide in Output"
            }
        } else if fa {
            "اجرای گزینه انتخاب‌شده"
        } else {
            "Run Selected Action"
        },
    );
}

fn update_busy_ui(h: &UiHandles, lang: UiLang, busy: bool) {
    let enable = if busy { 0 } else { 1 };
    unsafe {
        EnableWindow(h.h_btn_run_selected as HWND, enable);
        EnableWindow(h.h_btn_quick_unlock as HWND, enable);
        EnableWindow(h.h_btn_quick_rollback as HWND, enable);
        EnableWindow(h.h_btn_refresh as HWND, enable);
        EnableWindow(h.h_list_options as HWND, enable);
    }
    let fa = lang == UiLang::Fa;
    set_win_text(
        h.h_status_badge as HWND,
        if busy {
            if fa {
                "وضعیت: در حال اجرا..."
            } else {
                "Status: Running..."
            }
        } else if fa {
            "وضعیت: آماده"
        } else {
            "Status: Ready"
        },
    );
    unsafe {
        InvalidateRect(h.h_btn_run_selected as HWND, null(), 1);
        InvalidateRect(h.h_btn_quick_unlock as HWND, null(), 1);
        InvalidateRect(h.h_btn_quick_rollback as HWND, null(), 1);
        InvalidateRect(h.h_btn_refresh as HWND, null(), 1);
    }
}

fn rebuild_labels_and_direction(h: &UiHandles, rebuild_guide_box: bool) {
    let lang = UI_LANG.with(Cell::get);
    let selected_idx = UI_SELECTED.with(Cell::get);
    let busy = UI_BUSY.with(Cell::get);
    let fa = lang == UiLang::Fa;

    if rebuild_guide_box {
        let old = UI_GUIDE_EDIT.with(Cell::get) as HWND;
        if !old.is_null() {
            unsafe {
                DestroyWindow(old);
            }
        }
        let new_edit = create_guide_edit(h.hwnd as HWND, lang, h.font_ui as HFONT, h.dpi);
        UI_GUIDE_EDIT.with(|c| c.set(new_edit as usize));
    }

    set_win_text(
        h.hwnd as HWND,
        if fa {
            concat!(
                "Antigravity SmartDNS Desktop v",
                env!("CARGO_PKG_VERSION"),
                " — کنترل پنل بومی ویندوز"
            )
        } else {
            concat!(
                "Antigravity SmartDNS Desktop v",
                env!("CARGO_PKG_VERSION"),
                " — Native Windows Control Center"
            )
        },
    );
    set_win_text(
        h.h_header_title as HWND,
        if fa {
            concat!(
                "مرکز کنترل آنتی‌گراویتی اسمارت‌دی‌ان‌اس  v",
                env!("CARGO_PKG_VERSION")
            )
        } else {
            concat!(
                "Antigravity SmartDNS Desktop  v",
                env!("CARGO_PKG_VERSION")
            )
        },
    );
    set_win_text(
        h.h_header_sub as HWND,
        if fa {
            "پنجره بومی ویندوز (بدون مرورگر) — راهنمای کامل هر گزینه پیش از اجرا"
        } else {
            "Native Windows Desktop UI (No Browser) — Full Guide for Every Option"
        },
    );
    set_win_text(
        h.h_btn_refresh as HWND,
        if fa {
            "بررسی وضعیت"
        } else {
            "Refresh Status"
        },
    );
    set_win_text(
        h.h_btn_lang as HWND,
        if fa {
            "English / فارسی"
        } else {
            "فارسی / English"
        },
    );
    set_win_text(h.h_btn_exit as HWND, if fa { "خروج" } else { "Exit" });
    set_win_text(
        h.h_list_label as HWND,
        if fa {
            "فهرست گزینه‌ها (برای دیدن توضیح کلیک کنید)"
        } else {
            "Options List (Click an item for full details)"
        },
    );
    set_win_text(
        h.h_btn_quick_unlock as HWND,
        if fa {
            "فعال‌سازی سریع"
        } else {
            "Quick Unlock"
        },
    );
    set_win_text(
        h.h_btn_quick_rollback as HWND,
        if fa {
            "بازگشت ایمن"
        } else {
            "Safe Rollback"
        },
    );
    set_win_text(
        h.h_out_label as HWND,
        if fa {
            "خروجی زنده موتور برنامه"
        } else {
            "Live Engine Output"
        },
    );
    set_win_text(h.h_btn_copy as HWND, if fa { "کپی خروجی" } else { "Copy Output" });
    set_win_text(h.h_btn_clear as HWND, if fa { "پاک کردن" } else { "Clear" });

    layout_controls(h);
    populate_list(h, lang, selected_idx);
    update_selected_guide(h, lang, selected_idx);
    update_busy_ui(h, lang, busy);
}

fn set_output(h: &UiHandles, text: &str) {
    UI_LAST_OUTPUT.with(|cell| {
        *cell.borrow_mut() = text.to_owned();
    });
    set_win_text(h.h_out_edit as HWND, text);
}

fn trigger_command(h: &UiHandles, cmd: &str) {
    if UI_BUSY.with(Cell::get) {
        return;
    }
    let lang = UI_LANG.with(Cell::get);

    if cmd == "guide" {
        let opt = &OPTIONS[OPTIONS.len() - 1];
        let text = match lang {
            UiLang::Fa => opt.guide_fa,
            UiLang::En => opt.guide_en,
        };
        set_output(h, text);
        return;
    }

    UI_BUSY.with(|c| c.set(true));
    update_busy_ui(h, lang, true);

    let running_msg = match lang {
        UiLang::Fa => format!("در حال اجرای دستور ({cmd}) ... لطفاً چند لحظه صبر کنید."),
        UiLang::En => format!("> Running: {cmd} ... Please wait."),
    };
    set_output(h, &running_msg);

    let hwnd_val = h.hwnd;
    let cmd_owned = cmd.to_owned();
    let lang_arg = match lang {
        UiLang::Fa => "fa",
        UiLang::En => "en",
    };

    std::thread::spawn(move || {
        let result = run_subcommand(&cmd_owned, lang_arg);
        let boxed = Box::into_raw(Box::new(result));
        let posted = unsafe { PostMessageW(hwnd_val as HWND, WM_APP_CMD_DONE, 0, boxed as isize) };
        if posted == 0 {
            unsafe {
                drop(Box::from_raw(boxed));
            }
        }
    });
}

fn run_subcommand(action: &str, lang_arg: &str) -> CommandResult {
    let mut args: Vec<&str> = match action {
        "status" => vec!["status"],
        "unlock" => vec!["unlock"],
        "patch-files" => vec!["patch-files"],
        "dns" => vec!["dns"],
        "tune" => vec!["tune"],
        "diagnostics" => vec!["diagnostics"],
        "doctor" => vec!["doctor"],
        "doctor-fix" => vec!["doctor", "--fix"],
        "rollback" => vec!["rollback"],
        "report" => vec!["report"],
        _ => {
            return CommandResult {
                command: action.to_owned(),
                ok: false,
                exit_code: -1,
                output: format!("Unsupported action: {action}"),
            };
        }
    };
    args.push("--lang");
    args.push(lang_arg);

    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            return CommandResult {
                command: action.to_owned(),
                ok: false,
                exit_code: -1,
                output: format!("Cannot locate executable: {e}"),
            };
        }
    };

    match Command::new(exe)
        .args(&args)
        .stdin(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => {
            let stdout = strip_ansi_codes(&String::from_utf8_lossy(&out.stdout));
            let stderr = strip_ansi_codes(&String::from_utf8_lossy(&out.stderr));
            let mut combined = String::new();
            if !stdout.trim().is_empty() {
                combined.push_str(stdout.trim());
            }
            if !stderr.trim().is_empty() {
                if !combined.is_empty() {
                    combined.push_str("\n\n");
                }
                combined.push_str(stderr.trim());
            }
            let code = out.status.code().unwrap_or(-1);
            if combined.is_empty() {
                combined = format!("Completed ({action}) with exit code {code}.");
            }
            CommandResult {
                command: action.to_owned(),
                ok: out.status.success(),
                exit_code: code,
                output: combined,
            }
        }
        Err(e) => CommandResult {
            command: action.to_owned(),
            ok: false,
            exit_code: -1,
            output: format!("Execution failed: {e}"),
        },
    }
}

unsafe fn draw_card(hdc: HDC, rc: Rect, brush: HBRUSH, pen: HPEN, radius: i32) {
    if rc.right <= rc.left || rc.bottom <= rc.top {
        return;
    }
    let old_brush = SelectObject(hdc, brush);
    let old_pen = SelectObject(hdc, pen);
    RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
    SelectObject(hdc, old_pen);
    SelectObject(hdc, old_brush);
}

unsafe fn draw_owner_button(dis: &DrawItemStruct, h: &UiHandles) {
    let disabled = (dis.item_state & ODS_DISABLED) != 0;
    let pressed = (dis.item_state & ODS_SELECTED) != 0;

    let (fill_brush, border_pen, text_color) = if disabled {
        (h.brush_disabled as HBRUSH, h.pen_border as HPEN, CLR_DISABLED_INK)
    } else {
        match dis.ctl_id as usize {
            ID_BTN_RUN_SELECTED => (
                if pressed {
                    h.brush_emerald_dark as HBRUSH
                } else {
                    h.brush_emerald as HBRUSH
                },
                h.pen_border as HPEN,
                CLR_CARD,
            ),
            ID_BTN_QUICK_UNLOCK => (
                if pressed {
                    h.brush_teal_dark as HBRUSH
                } else {
                    h.brush_teal as HBRUSH
                },
                h.pen_border as HPEN,
                CLR_CARD,
            ),
            ID_BTN_QUICK_ROLLBACK => (
                if pressed {
                    h.brush_sec_pressed as HBRUSH
                } else {
                    h.brush_danger_bg as HBRUSH
                },
                h.pen_danger as HPEN,
                CLR_DANGER_INK,
            ),
            _ => (
                if pressed {
                    h.brush_sec_pressed as HBRUSH
                } else {
                    h.brush_card as HBRUSH
                },
                h.pen_border as HPEN,
                CLR_INK,
            ),
        }
    };

    FillRect(dis.h_dc, &dis.rc_item, h.brush_card as HBRUSH);
    let rad = s(8, h.dpi);
    let old_brush = SelectObject(dis.h_dc, fill_brush);
    let old_pen = SelectObject(dis.h_dc, border_pen);
    RoundRect(
        dis.h_dc,
        dis.rc_item.left,
        dis.rc_item.top,
        dis.rc_item.right,
        dis.rc_item.bottom,
        rad,
        rad,
    );
    SelectObject(dis.h_dc, old_pen);
    SelectObject(dis.h_dc, old_brush);

    let fa = UI_LANG.with(Cell::get) == UiLang::Fa;
    let selected_idx = UI_SELECTED.with(Cell::get);
    let label = match dis.ctl_id as usize {
        ID_BTN_RUN_SELECTED => {
            let opt = OPTIONS.get(selected_idx).unwrap_or(&OPTIONS[0]);
            if opt.is_info_only {
                if fa { "نمایش راهنما در خروجی" } else { "Show Guide in Output" }
            } else if fa {
                "اجرای گزینه انتخاب‌شده"
            } else {
                "Run Selected Action"
            }
        }
        ID_BTN_QUICK_UNLOCK => if fa { "فعال‌سازی سریع" } else { "Quick Unlock" },
        ID_BTN_QUICK_ROLLBACK => if fa { "بازگشت ایمن" } else { "Safe Rollback" },
        ID_BTN_REFRESH => if fa { "بررسی وضعیت" } else { "Refresh Status" },
        ID_BTN_LANG => if fa { "English / فارسی" } else { "فارسی / English" },
        ID_BTN_EXIT => if fa { "خروج" } else { "Exit" },
        ID_BTN_COPY => if fa { "کپی خروجی" } else { "Copy Output" },
        ID_BTN_CLEAR => if fa { "پاک کردن" } else { "Clear" },
        _ => "",
    };

    let mut text_rc = dis.rc_item;
    let old_font = SelectObject(dis.h_dc, h.font_bold as *mut c_void);
    SetBkMode(dis.h_dc, TRANSPARENT);
    SetTextColor(dis.h_dc, text_color);
    let w = wide(label);
    let mut flags = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
    if fa {
        flags |= DT_RTLREADING;
    }
    DrawTextW(dis.h_dc, w.as_ptr(), -1, &mut text_rc, flags);
    SelectObject(dis.h_dc, old_font);
}

unsafe fn draw_list_item(dis: &DrawItemStruct, h: &UiHandles) {
    let idx = dis.item_id as usize;
    let Some(opt) = OPTIONS.get(idx) else {
        return;
    };
    let selected = (dis.item_state & ODS_SELECTED) != 0;
    let fa = UI_LANG.with(Cell::get) == UiLang::Fa;

    FillRect(
        dis.h_dc,
        &dis.rc_item,
        if selected {
            h.brush_emerald_soft as HBRUSH
        } else {
            h.brush_card as HBRUSH
        },
    );

    if selected {
        let bar_w = s(4, h.dpi);
        let accent_rc = if fa {
            Rect {
                left: dis.rc_item.right - bar_w,
                top: dis.rc_item.top + s(4, h.dpi),
                right: dis.rc_item.right,
                bottom: dis.rc_item.bottom - s(4, h.dpi),
            }
        } else {
            Rect {
                left: dis.rc_item.left,
                top: dis.rc_item.top + s(4, h.dpi),
                right: dis.rc_item.left + bar_w,
                bottom: dis.rc_item.bottom - s(4, h.dpi),
            }
        };
        FillRect(dis.h_dc, &accent_rc, h.brush_emerald as HBRUSH);
    } else {
        let div_rc = Rect {
            left: dis.rc_item.left + s(8, h.dpi),
            top: dis.rc_item.bottom - 1,
            right: dis.rc_item.right - s(8, h.dpi),
            bottom: dis.rc_item.bottom,
        };
        let div_brush = CreateSolidBrush(CLR_DIVIDER);
        FillRect(dis.h_dc, &div_rc, div_brush);
        DeleteObject(div_brush);
    }

    let mut text_rc = Rect {
        left: dis.rc_item.left + s(12, h.dpi),
        top: dis.rc_item.top,
        right: dis.rc_item.right - s(12, h.dpi),
        bottom: dis.rc_item.bottom,
    };
    let text = if fa { opt.list_fa } else { opt.list_en };
    let w = wide(text);
    let old_font = SelectObject(
        dis.h_dc,
        if selected { h.font_bold } else { h.font_ui } as *mut c_void,
    );
    SetBkMode(dis.h_dc, TRANSPARENT);
    SetTextColor(
        dis.h_dc,
        if selected { CLR_EMERALD_INK } else { CLR_INK },
    );
    let flags = if fa {
        DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_RTLREADING
    } else {
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS
    };
    DrawTextW(dis.h_dc, w.as_ptr(), -1, &mut text_rc, flags);
    SelectObject(dis.h_dc, old_font);
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize {
    match msg {
        WM_CREATE => {
            let hdc_screen = GetDC(null_mut());
            let dpi = if !hdc_screen.is_null() {
                let d = GetDeviceCaps(hdc_screen, LOGPIXELSY).max(96);
                ReleaseDC(null_mut(), hdc_screen);
                d
            } else {
                96
            };

            let h_instance = GetModuleHandleW(null());
            let font_title = create_font(20, dpi, FW_BOLD, "Tahoma");
            let font_bold = create_font(15, dpi, FW_BOLD, "Tahoma");
            let font_ui = create_font(15, dpi, FW_NORMAL, "Tahoma");
            let font_mono = create_font(14, dpi, FW_NORMAL, "Consolas");

            let brush_canvas = CreateSolidBrush(CLR_CANVAS);
            let brush_card = CreateSolidBrush(CLR_CARD);
            let brush_out = CreateSolidBrush(CLR_OUT_BG);
            let brush_emerald = CreateSolidBrush(CLR_EMERALD);
            let brush_emerald_dark = CreateSolidBrush(CLR_EMERALD_DARK);
            let brush_emerald_soft = CreateSolidBrush(CLR_EMERALD_SOFT);
            let brush_teal = CreateSolidBrush(CLR_TEAL);
            let brush_teal_dark = CreateSolidBrush(CLR_TEAL_DARK);
            let brush_danger_bg = CreateSolidBrush(CLR_DANGER_BG);
            let brush_sec_pressed = CreateSolidBrush(CLR_BTN_SEC_PRESSED);
            let brush_disabled = CreateSolidBrush(CLR_DISABLED_BG);

            let pen_border = CreatePen(PS_SOLID, 1, CLR_CARD_BORDER);
            let pen_danger = CreatePen(PS_SOLID, 1, CLR_DANGER_BORDER);
            let pen_divider = CreatePen(PS_SOLID, 1, CLR_DIVIDER);

            let initial_lang = match crate::i18n::current() {
                crate::i18n::Lang::En => UiLang::En,
                crate::i18n::Lang::Fa => UiLang::Fa,
            };
            UI_LANG.with(|c| c.set(initial_lang));
            let static_align = if initial_lang == UiLang::Fa { SS_RIGHT } else { SS_LEFT };
            let static_ex = if initial_lang == UiLang::Fa { WS_EX_RTLREADING } else { 0 };

            let h_header_title = create_child(
                static_ex,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | static_align,
                hwnd,
                ID_HEADER_TITLE,
                h_instance,
            );
            let h_header_sub = create_child(
                static_ex,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | static_align,
                hwnd,
                ID_HEADER_SUB,
                h_instance,
            );
            let h_btn_refresh = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_BTN_REFRESH,
                h_instance,
            );
            let h_btn_lang = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_BTN_LANG,
                h_instance,
            );
            let h_btn_exit = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_BTN_EXIT,
                h_instance,
            );
            let h_list_label = create_child(
                static_ex,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | static_align,
                hwnd,
                ID_LIST_LABEL,
                h_instance,
            );
            let h_list_options = create_child(
                0,
                "LISTBOX",
                "",
                WS_CHILD
                    | WS_VISIBLE
                    | WS_TABSTOP
                    | WS_VSCROLL
                    | LBS_NOTIFY
                    | LBS_OWNERDRAWFIXED
                    | LBS_HASSTRINGS
                    | LBS_NOINTEGRALHEIGHT,
                hwnd,
                ID_LIST_OPTIONS,
                h_instance,
            );
            let h_guide_title = create_child(
                static_ex,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | static_align | SS_NOTIFY,
                hwnd,
                ID_GUIDE_TITLE,
                h_instance,
            );
            let h_guide_edit = create_guide_edit(hwnd, initial_lang, font_ui, dpi);
            UI_GUIDE_EDIT.with(|c| c.set(h_guide_edit as usize));

            let h_btn_run_selected = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_BTN_RUN_SELECTED,
                h_instance,
            );
            let h_btn_quick_unlock = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_BTN_QUICK_UNLOCK,
                h_instance,
            );
            let h_btn_quick_rollback = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_BTN_QUICK_ROLLBACK,
                h_instance,
            );
            let h_out_label = create_child(
                static_ex,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | static_align,
                hwnd,
                ID_OUT_LABEL,
                h_instance,
            );
            let h_status_badge = create_child(
                static_ex,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | static_align,
                hwnd,
                ID_STATUS_BADGE,
                h_instance,
            );
            let h_btn_copy = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_BTN_COPY,
                h_instance,
            );
            let h_btn_clear = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
                hwnd,
                ID_BTN_CLEAR,
                h_instance,
            );
            let h_out_edit = create_child(
                0,
                "EDIT",
                "",
                WS_CHILD
                    | WS_VISIBLE
                    | WS_VSCROLL
                    | WS_HSCROLL
                    | ES_LEFT
                    | ES_MULTILINE
                    | ES_AUTOVSCROLL
                    | ES_AUTOHSCROLL
                    | ES_READONLY,
                hwnd,
                ID_OUT_EDIT,
                h_instance,
            );

            set_font(h_header_title, font_title);
            set_font(h_header_sub, font_ui);
            set_font(h_list_label, font_bold);
            set_font(h_list_options, font_ui);
            set_font(h_guide_title, font_bold);
            set_font(h_out_label, font_bold);
            set_font(h_status_badge, font_ui);
            set_font(h_out_edit, font_mono);

            SendMessageW(h_list_options, LB_SETITEMHEIGHT, 0, s(38, dpi) as isize);
            SendMessageW(h_out_edit, EM_LIMITTEXT, 0, 0);
            apply_margins(h_out_edit, s(10, dpi) as usize);

            let handles = UiHandles {
                dpi,
                hwnd: hwnd as usize,
                h_header_title: h_header_title as usize,
                h_header_sub: h_header_sub as usize,
                h_btn_refresh: h_btn_refresh as usize,
                h_btn_lang: h_btn_lang as usize,
                h_btn_exit: h_btn_exit as usize,
                h_list_label: h_list_label as usize,
                h_list_options: h_list_options as usize,
                h_guide_title: h_guide_title as usize,
                h_btn_run_selected: h_btn_run_selected as usize,
                h_btn_quick_unlock: h_btn_quick_unlock as usize,
                h_btn_quick_rollback: h_btn_quick_rollback as usize,
                h_out_label: h_out_label as usize,
                h_status_badge: h_status_badge as usize,
                h_btn_copy: h_btn_copy as usize,
                h_btn_clear: h_btn_clear as usize,
                h_out_edit: h_out_edit as usize,
                font_title: font_title as usize,
                font_bold: font_bold as usize,
                font_ui: font_ui as usize,
                font_mono: font_mono as usize,
                brush_canvas: brush_canvas as usize,
                brush_card: brush_card as usize,
                brush_out: brush_out as usize,
                brush_emerald: brush_emerald as usize,
                brush_emerald_dark: brush_emerald_dark as usize,
                brush_emerald_soft: brush_emerald_soft as usize,
                brush_teal: brush_teal as usize,
                brush_teal_dark: brush_teal_dark as usize,
                brush_danger_bg: brush_danger_bg as usize,
                brush_sec_pressed: brush_sec_pressed as usize,
                brush_disabled: brush_disabled as usize,
                pen_border: pen_border as usize,
                pen_danger: pen_danger as usize,
                pen_divider: pen_divider as usize,
            };
            let _ = UI_HANDLES.set(handles);
            rebuild_labels_and_direction(&handles, false);
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = l_param as *mut MinMaxInfo;
            if !mmi.is_null() {
                let dpi = UI_HANDLES.get().map(|h| h.dpi).unwrap_or(96);
                (*mmi).pt_min_track_size = Point {
                    x: s(880, dpi),
                    y: s(600, dpi),
                };
            }
            0
        }
        WM_SIZE => {
            if let Some(h) = UI_HANDLES.get() {
                layout_controls(h);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PaintStruct = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(h) = UI_HANDLES.get() {
                let rad = s(10, h.dpi);
                let mut client = Rect { left: 0, top: 0, right: 0, bottom: 0 };
                GetClientRect(hwnd, &mut client);
                FillRect(hdc, &client, h.brush_canvas as HBRUSH);
                draw_card(
                    hdc,
                    UI_HEADER_RECT.with(Cell::get),
                    h.brush_card as HBRUSH,
                    h.pen_border as HPEN,
                    rad,
                );
                draw_card(
                    hdc,
                    UI_LIST_CARD_RECT.with(Cell::get),
                    h.brush_card as HBRUSH,
                    h.pen_border as HPEN,
                    rad,
                );
                draw_card(
                    hdc,
                    UI_GUIDE_CARD_RECT.with(Cell::get),
                    h.brush_card as HBRUSH,
                    h.pen_border as HPEN,
                    rad,
                );
                draw_card(
                    hdc,
                    UI_OUT_CARD_RECT.with(Cell::get),
                    h.brush_card as HBRUSH,
                    h.pen_border as HPEN,
                    rad,
                );
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_MEASUREITEM => {
            let mis = l_param as *mut MeasureItemStruct;
            if !mis.is_null() && (*mis).ctl_id as usize == ID_LIST_OPTIONS {
                let dpi = UI_HANDLES.get().map(|h| h.dpi).unwrap_or(96);
                (*mis).item_height = s(38, dpi) as u32;
            }
            1
        }
        WM_DRAWITEM => {
            let dis = l_param as *const DrawItemStruct;
            if !dis.is_null() {
                if let Some(h) = UI_HANDLES.get() {
                    let dis_ref = &*dis;
                    if dis_ref.ctl_id as usize == ID_LIST_OPTIONS {
                        draw_list_item(dis_ref, h);
                    } else {
                        draw_owner_button(dis_ref, h);
                    }
                    return 1;
                }
            }
            0
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            let ctrl = l_param as usize;
            let hdc = w_param as HDC;
            if let Some(h) = UI_HANDLES.get() {
                if ctrl == h.h_out_edit {
                    SetTextColor(hdc, CLR_INK);
                    SetBkColor(hdc, CLR_OUT_BG);
                    return h.brush_out as isize;
                }
                if ctrl == h.h_header_sub || ctrl == h.h_status_badge {
                    SetTextColor(hdc, CLR_MUTED);
                    SetBkColor(hdc, CLR_CARD);
                    return h.brush_card as isize;
                }
                if ctrl == h.h_guide_title || ctrl == h.h_list_label || ctrl == h.h_out_label {
                    SetTextColor(hdc, CLR_EMERALD_INK);
                    SetBkColor(hdc, CLR_CARD);
                    return h.brush_card as isize;
                }
                SetTextColor(hdc, CLR_INK);
                SetBkColor(hdc, CLR_CARD);
                return h.brush_card as isize;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }
        WM_COMMAND => {
            let id = w_param & 0xFFFF;
            let code = ((w_param >> 16) & 0xFFFF) as u16;
            if let Some(h) = UI_HANDLES.get() {
                match id {
                    ID_LIST_OPTIONS => {
                        if code == LBN_SELCHANGE || code == LBN_DBLCLK {
                            let sel = SendMessageW(h.h_list_options as HWND, LB_GETCURSEL, 0, 0);
                            if sel >= 0 && (sel as usize) < OPTIONS.len() {
                                let idx = sel as usize;
                                UI_SELECTED.with(|c| c.set(idx));
                                update_selected_guide(h, UI_LANG.with(Cell::get), idx);
                                InvalidateRect(h.h_btn_run_selected as HWND, null(), 1);
                            }
                        }
                    }
                    ID_BTN_LANG => {
                        let next = match UI_LANG.with(Cell::get) {
                            UiLang::Fa => UiLang::En,
                            UiLang::En => UiLang::Fa,
                        };
                        UI_LANG.with(|c| c.set(next));
                        rebuild_labels_and_direction(h, true);
                    }
                    ID_BTN_REFRESH => {
                        trigger_command(h, "status");
                    }
                    ID_BTN_RUN_SELECTED => {
                        let idx = UI_SELECTED.with(Cell::get);
                        let cmd = OPTIONS.get(idx).unwrap_or(&OPTIONS[0]).cmd;
                        trigger_command(h, cmd);
                    }
                    ID_BTN_QUICK_UNLOCK => {
                        UI_SELECTED.with(|c| c.set(1));
                        SendMessageW(h.h_list_options as HWND, LB_SETCURSEL, 1, 0);
                        update_selected_guide(h, UI_LANG.with(Cell::get), 1);
                        trigger_command(h, "unlock");
                    }
                    ID_BTN_QUICK_ROLLBACK => {
                        UI_SELECTED.with(|c| c.set(8));
                        SendMessageW(h.h_list_options as HWND, LB_SETCURSEL, 8, 0);
                        update_selected_guide(h, UI_LANG.with(Cell::get), 8);
                        trigger_command(h, "rollback");
                    }
                    ID_BTN_COPY => {
                        let text = UI_LAST_OUTPUT.with(|cell| cell.borrow().clone());
                        copy_text_to_clipboard(h.hwnd as HWND, &text);
                        let badge = match UI_LANG.with(Cell::get) {
                            UiLang::Fa => "وضعیت: متن در کلیپ‌بورد کپی شد",
                            UiLang::En => "Status: Copied to clipboard",
                        };
                        set_win_text(h.h_status_badge as HWND, badge);
                    }
                    ID_BTN_CLEAR => {
                        set_output(h, "");
                    }
                    ID_BTN_EXIT => {
                        DestroyWindow(hwnd);
                    }
                    _ => {}
                }
            }
            0
        }
        WM_APP_CMD_DONE => {
            if l_param != 0 {
                let result = Box::from_raw(l_param as *mut CommandResult);
                if let Some(h) = UI_HANDLES.get() {
                    UI_BUSY.with(|c| c.set(false));
                    update_busy_ui(h, UI_LANG.with(Cell::get), false);
                    let header = if result.ok {
                        format!("[OK: {}]", result.command)
                    } else {
                        format!("[Exit {}: {}]", result.exit_code, result.command)
                    };
                    let text = format!("{header}\n\n{}", result.output);
                    set_output(h, &text);
                }
            }
            0
        }
        WM_DESTROY => {
            if let Some(h) = UI_HANDLES.get() {
                DeleteObject(h.font_title as *mut c_void);
                DeleteObject(h.font_bold as *mut c_void);
                DeleteObject(h.font_ui as *mut c_void);
                DeleteObject(h.font_mono as *mut c_void);
                DeleteObject(h.brush_canvas as *mut c_void);
                DeleteObject(h.brush_card as *mut c_void);
                DeleteObject(h.brush_out as *mut c_void);
                DeleteObject(h.brush_emerald as *mut c_void);
                DeleteObject(h.brush_emerald_dark as *mut c_void);
                DeleteObject(h.brush_emerald_soft as *mut c_void);
                DeleteObject(h.brush_teal as *mut c_void);
                DeleteObject(h.brush_teal_dark as *mut c_void);
                DeleteObject(h.brush_danger_bg as *mut c_void);
                DeleteObject(h.brush_sec_pressed as *mut c_void);
                DeleteObject(h.brush_disabled as *mut c_void);
                DeleteObject(h.pen_border as *mut c_void);
                DeleteObject(h.pen_danger as *mut c_void);
                DeleteObject(h.pen_divider as *mut c_void);
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

pub fn run_windows_ui() {
    unsafe {
        SetProcessDPIAware();
        FreeConsole();

        let icc = InitCommonControlsEx {
            dw_size: std::mem::size_of::<InitCommonControlsEx>() as u32,
            dw_icc: ICC_STANDARD_CLASSES | ICC_WIN95_CLASSES,
        };
        InitCommonControlsEx(&icc);

        let hdc_screen = GetDC(null_mut());
        let dpi = if !hdc_screen.is_null() {
            let d = GetDeviceCaps(hdc_screen, LOGPIXELSY).max(96);
            ReleaseDC(null_mut(), hdc_screen);
            d
        } else {
            96
        };

        let h_instance = GetModuleHandleW(null());
        let class_name = wide("AntigravitySmartDnsDesktopWindow");

        let mut icon = LoadIconW(h_instance, 1 as *const u16);
        if icon.is_null() {
            icon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        let cursor = LoadCursorW(null_mut(), IDC_ARROW);
        let bg_brush = CreateSolidBrush(CLR_CANVAS);

        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn_wnd_proc: wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: icon,
            h_cursor: cursor,
            hbr_background: bg_brush,
            lpsz_menu_name: null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: icon,
        };

        if RegisterClassExW(&wc) == 0 {
            DeleteObject(bg_brush);
            crate::ui::run_app();
            return;
        }

        let title = wide("Antigravity SmartDNS Desktop");
        let hwnd = CreateWindowExW(
            WS_EX_APPWINDOW,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            s(1120, dpi),
            s(760, dpi),
            null_mut(),
            null_mut(),
            h_instance,
            null_mut(),
        );

        if hwnd.is_null() {
            DeleteObject(bg_brush);
            crate::ui::run_app();
            return;
        }

        ShowWindow(hwnd, SW_SHOWNORMAL);
        UpdateWindow(hwnd);

        if let Some(h) = UI_HANDLES.get() {
            trigger_command(h, "status");
        }

        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        DeleteObject(bg_brush);
    }
}
