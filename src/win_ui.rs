//! Native Windows Desktop Control Center (Win32 GUI — Zero Web Browser / Zero Local HTTP Server).
//! Every option explains what it is, how it relates to Antigravity & networking, and what exact
//! changes occur on Windows when executed.

use std::cell::RefCell;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::ptr::{null, null_mut};

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HMENU = *mut c_void;
type HFONT = *mut c_void;
type HBRUSH = *mut c_void;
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
const WS_BORDER: u32 = 0x0080_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_HSCROLL: u32 = 0x0010_0000;
const WS_TABSTOP: u32 = 0x0001_0000;

const WS_EX_APPWINDOW: u32 = 0x0004_0000;
const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;

const BS_PUSHBUTTON: u32 = 0x0000_0000;
const BS_DEFPUSHBUTTON: u32 = 0x0000_0001;
const SS_LEFT: u32 = 0x0000_0000;

const LBS_NOTIFY: u32 = 0x0001;
const LBS_NOINTEGRALHEIGHT: u32 = 0x0100;

const ES_LEFT: u32 = 0x0000;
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
const WM_GETMINMAXINFO: u32 = 0x0024;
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
const FW_SEMIBOLD: i32 = 600;
const FW_BOLD: i32 = 700;
const DEFAULT_CHARSET: u32 = 1;
const OUT_DEFAULT_PRECIS: u32 = 0;
const CLIP_DEFAULT_PRECIS: u32 = 0;
const CLEARTYPE_QUALITY: u32 = 5;
const DEFAULT_PITCH: u32 = 0;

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
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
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
    fn DeleteObject(ho: *mut c_void) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn SetBkColor(hdc: HDC, color: u32) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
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
        list_fa: "۱. بررسی وضعیت فعلی سیستم (Status)",
        list_en: "1. Check Current System Status",
        title_fa: "وضعیت فعلی سیستم، سرویس SmartDNS و فایل‌های Antigravity",
        title_en: "Current System Status, SmartDNS Service & Antigravity Files",
        guide_fa: "۱) این گزینه چیست؟\n\
یک بررسی فقط-خواندنی (Read-Only) که وضعیت فعلی تمام اجزای برنامه را در لحظه نمایش می‌دهد.\n\n\
۲) چه ربطی به Antigravity و اتصال شما دارد؟\n\
برای کارکرد صحیح Antigravity و سرویس‌های هوش مصنوعی گوگل، هم فایل‌های برنامه و هم مسیریابی DNS باید هماهنگ باشند. این بخش دقیقاً نشان می‌دهد کدام قسمت آماده است و کدام قسمت مشکل دارد.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• هیچ فایلی تغییر نمی‌کند و هیچ تنظیمی دستکاری نمی‌شود.\n\
• وضعیت سرویس پس‌زمینه SmartDNS (پورت 127.0.0.1:53) و قوانین NRPT ویندوز خوانده می‌شود.\n\
• وضعیت فایل‌های نصب‌شده Antigravity IDE، Language Server و agy CLI بررسی می‌شود.\n\
• فایل پشتیبان و وضعیت آخرین وضعیت مدل در لاگ‌ها چک می‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
قبل و بعد از فعال‌سازی یا بازگشت ایمن، یا هر زمان که مطمئن نیستید اتصال فعال است یا نه.",
        guide_en: "1) What Is This?\n\
A strictly read-only inspection that reports the live status of all components on your PC.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
Both Antigravity's application endpoints and Windows SmartDNS routing must work together. This view shows exactly what is active, patched, or failing.\n\n\
3) What Happens When Executed?\n\
• Zero files or system settings are modified.\n\
• Checks the local SmartDNS relay (127.0.0.1:53) and Windows NRPT rules.\n\
• Scans Antigravity IDE, Language Server, and agy CLI patch state.\n\n\
4) When to Use It?\n\
Before or after enabling/rolling back, or whenever you want to verify if everything is active.",
    },
    OptionSpec {
        cmd: "unlock",
        is_info_only: false,
        list_fa: "۲. فعال‌سازی کامل هوشمند (Unlock All)",
        list_en: "2. Full Activation (App Patch + SmartDNS)",
        title_fa: "فعال‌سازی کامل: وصله فایل‌های Antigravity + راه‌اندازی SmartDNS",
        title_en: "Full Activation: Patch Antigravity + Configure SmartDNS",
        guide_fa: "۱) این گزینه چیست؟\n\
گزینه اصلی و کامل برنامه است که هر دو بخش «وصله فایل‌های نرم‌افزار» و «تنظیم مسیریابی SmartDNS» را با هم انجام می‌دهد.\n\n\
۲) چه ربطی به Antigravity و اتصال شما دارد؟\n\
Antigravity و ابزارهای جانبی آن برای اتصال به سرورهای Google AI و Gemini بدون نیاز به VPN سراسری، هم به اصلاح مسیرهای داخلی در فایل‌های برنامه و هم به هدایت DNS دامنه‌های مرتبط از طریق رله محلی نیاز دارند.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• ابتدا از وجود یا تداخل VPNهای حالت TUN بررسی به عمل می‌آید.\n\
• از فایل‌های اصلی Antigravity IDE، Language Server و agy CLI نسخه پشتیبان ایمن گرفته می‌شود و سپس وصله اعمال می‌گردد.\n\
• کش‌های V8 مربوط به IDE پاک‌سازی می‌شود تا تغییرات فوراً دیده شوند.\n\
• بهترین سرورهای DNS رمزنگاری‌شده (DoH) تست و رتبه‌بندی می‌شوند، رله محلی روی 127.0.0.1:53 اجرا و قوانین NRPT ویندوز فقط برای دامنه‌های مورد نیاز ثبت می‌شوند.\n\n\
۴) پیش‌نیاز و ارتباط با سایر گزینه‌ها:\n\
• پیش از اجرا، پنجره Antigravity را ببندید تا فایل‌ها قفل نباشند (در غیر این صورت برنامه بدون آسیب توقف ایمن می‌کند).\n\
• این گزینه ترکیب دو گزینه «فقط وصله فایل‌ها» و «فقط تنظیم SmartDNS» است و با گزینه «بازگشت ایمن (Rollback)» کاملاً قابل برگرداندن است.",
        guide_en: "1) What Is This?\n\
The main one-click activation that performs both Application File Patching and SmartDNS Split-Routing together.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
To reach Google AI & Gemini endpoints cleanly without a system-wide VPN, both the local Antigravity client endpoints and DNS resolution for AI domains must be coordinated.\n\n\
3) What Happens When Executed?\n\
• Checks for conflicting TUN-mode VPNs.\n\
• Creates verified backups of Antigravity IDE, Language Server, and agy CLI, then applies the patch and clears IDE V8 caches.\n\
• Ranks fast DoH resolvers, starts the local SmartDNS relay on 127.0.0.1:53, and registers Windows NRPT rules only for target Google AI domains.\n\n\
4) Prerequisites & Relation to Other Options:\n\
• Close Antigravity before running so files are not locked.\n\
• Combines 'Patch App Files Only' + 'Configure SmartDNS Only'. Fully reversible via 'Rollback'.",
    },
    OptionSpec {
        cmd: "patch-files",
        is_info_only: false,
        list_fa: "۳. فقط وصله فایل‌های برنامه (Patch Files)",
        list_en: "3. Patch Application Files Only",
        title_fa: "وصله کردن فایل‌های Antigravity بدون تغییر در DNS ویندوز",
        title_en: "Patch Antigravity Binaries/ASAR Only (No DNS Changes)",
        guide_fa: "۱) این گزینه چیست؟\n\
فقط فایل‌های اجرایی و اسکریپت‌های خود نرم‌افزار Antigravity را روی هارد دیسک آماده می‌کند و هیچ تغییری در تنظیمات شبکه یا DNS ویندوز نمی‌دهد.\n\n\
۲) چه ربطی به Antigravity و اتصال شما دارد؟\n\
هر بار که خود برنامه Antigravity آپدیت می‌شود، فایل‌های جدید جایگزین فایل‌های قبلی می‌شوند و تنظیمات قبلی پاک می‌گردد؛ در حالی که سرویس SmartDNS ممکن است هنوز فعال باشد. این گزینه فقط بخش فایل‌های برنامه را به‌روز می‌کند.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• مسیرهای نصب Antigravity IDE، سرور زبان (Language Server) و ابزار agy CLI شناسایی می‌شوند.\n\
• برای هر فایل، ابتدا نسخه پشتیبان اصلی ذخیره می‌شود.\n\
• وصله باینری و ASAR اعمال و کش V8 پاک می‌شود.\n\
• هیچ قانون NRPT، سرویس ویندوز یا فایل hosts تغییر نمی‌کند.\n\n\
۴) چه زمانی استفاده کنید؟\n\
وقتی Antigravity به‌روزرسانی شده و فقط نیاز است فایل‌های نسخه جدید آن دوباره وصله شوند یا وقتی خودتان از DNS دیگری استفاده می‌کنید.",
        guide_en: "1) What Is This?\n\
Patches only the installed Antigravity application files on disk without touching Windows DNS or network settings.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
When Antigravity updates to a new version, its updated files overwrite previous patches while your SmartDNS relay may still be running.\n\n\
3) What Happens When Executed?\n\
• Scans Antigravity IDE, Language Server, and agy CLI paths.\n\
• Saves verified backups and applies binary/ASAR patches + clears V8 cache.\n\
• Does NOT modify Windows NRPT, hosts, or DNS relay services.\n\n\
4) When to Use It?\n\
Right after Antigravity updates itself, or if you manage DNS separately. Close Antigravity first.",
    },
    OptionSpec {
        cmd: "dns",
        is_info_only: false,
        list_fa: "۴. فقط تنظیم مسیریابی SmartDNS",
        list_en: "4. Configure SmartDNS / NRPT Only",
        title_fa: "تنظیم رله محلی SmartDNS و قوانین NRPT ویندوز (بدون دستکاری فایل‌های برنامه)",
        title_en: "Configure Local SmartDNS Relay & Windows NRPT Rules Only",
        guide_fa: "۱) این گزینه چیست؟\n\
بخش شبکه برنامه است که فقط سرویس رله محلی SmartDNS و قوانین مسیریابی دامنه‌ای ویندوز (NRPT) را تنظیم و فعال می‌کند.\n\n\
۲) چه ربطی به Antigravity و اتصال شما دارد؟\n\
به جای اینکه کل ترافیک اینترنت سیستم از یک VPN عبور کند، NRPT در ویندوز باعث می‌شود فقط درخواست‌های مربوط به دامنه‌های Antigravity و Gemini به رله محلی روی کامپیوتر شما ارسال شوند و بقیه سایت‌های عادی و ایرانی با سرعت اصلی اینترنت باز شوند.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• ارائه‌دهندگان DoH بررسی و بر اساس سرعت و سلامت رتبه‌بندی می‌شوند.\n\
• سرویس رله محلی روی 127.0.0.1:53 نصب یا راه‌اندازی می‌شود.\n\
• قوانین Split-DNS (NRPT) در رجیستری ویندوز (یا hosts در صورت نیاز) فقط برای دامنه‌های هدف ثبت می‌شوند.\n\
• به فایل‌های نصبی Antigravity دست زده نمی‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
زمانی که شبکه اینترنت یا DNS شما عوض شده، سرویس متوقف شده یا می‌خواهید فقط مسیریابی شبکه را بازسازی کنید.",
        guide_en: "1) What Is This?\n\
Sets up only the network layer: the local SmartDNS/DoH relay and Windows NRPT split-DNS rules.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
Instead of routing all PC traffic through a VPN, Windows NRPT routes only Antigravity/Gemini domains to the local SmartDNS forwarder while leaving normal traffic untouched.\n\n\
3) What Happens When Executed?\n\
• Probes and ranks DoH resolvers by speed and reachability.\n\
• Installs/starts the local DNS relay on 127.0.0.1:53.\n\
• Applies split-DNS NRPT rules in Windows Registry without touching Antigravity app files.\n\n\
4) When to Use It?\n\
When switching networks/ISPs or refreshing SmartDNS routing without re-patching Antigravity.",
    },
    OptionSpec {
        cmd: "tune",
        is_info_only: false,
        list_fa: "۵. بهینه‌سازی شبکه TCP ویندوز (Tune)",
        list_en: "5. Optimize Windows TCP Stack",
        title_fa: "بهینه‌سازی پارامترهای TCP ویندوز با ذخیره نسخه پشتیبان",
        title_en: "Optimize Windows TCP Stack (With Snapshot Backup)",
        guide_fa: "۱) این گزینه چیست؟\n\
تنظیمات سطح سیستم‌عامل پشته شبکه TCP ویندوز (مانند Window Auto-Tuning) را برای پایداری و سرعت بالاتر استریم پاسخ‌های مدل‌های هوش مصنوعی بهینه می‌کند.\n\n\
۲) چه ربطی به Antigravity و اتصال شما دارد؟\n\
پاسخ‌های مدل‌های هوش مصنوعی از طریق جریان‌های طولانی HTTP/2 و TLS رد و بدل می‌شوند. اگر بافر و تنظیمات TCP ویندوز محدود باشد، ممکن است اتصال در میان پاسخ قطع شود یا کندی رخ دهد.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• ابتدا مقادیر فعلی TCP ویندوز در یک فایل اسنپ‌شات (پشتیبان JSON) ذخیره می‌شود.\n\
• تنظیمات بهینه TCP روی ویندوز اعمال و بلافاصله صحت ثبت آن‌ها بررسی می‌شود.\n\
• در صورت اجرای «بازگشت ایمن (Rollback)» مقادیر قبلی از روی اسنپ‌شات برگردانده می‌شوند.\n\n\
۴) چه زمانی استفاده کنید؟\n\
اگر هنگام دریافت پاسخ از چت یا استریم طولانی با قطعی وسط پاسخ یا افت سرعت مواجه می‌شوید.",
        guide_en: "1) What Is This?\n\
Tunes Windows OS TCP stack parameters (such as Window Auto-Tuning) for smoother streaming connections.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
AI responses stream over persistent HTTP/2 & TLS connections; suboptimal TCP window settings can cause stalls or mid-stream drops.\n\n\
3) What Happens When Executed?\n\
• Saves a full snapshot of your current Windows TCP parameters before making changes.\n\
• Applies optimized TCP values and verifies them.\n\
• Automatically reversible via 'Rollback'.\n\n\
4) When to Use It?\n\
If responses stall mid-stream or feel sluggish despite a working DNS connection.",
    },
    OptionSpec {
        cmd: "diagnostics",
        is_info_only: false,
        list_fa: "۶. تست اتصال DNS و TLS (Diagnostics)",
        list_en: "6. Run Connection Diagnostics (DNS & TLS)",
        title_fa: "آزمایش زنده DNS، گواهی TLS و دسترسی به سرورهای Google AI و Gemini",
        title_en: "Live Diagnostics: DNS, TLS Certificates & Google AI Endpoints",
        guide_fa: "۱) این گزینه چیست؟\n\
یک آزمایش کامل اتصال شبکه که دسترسی واقعی سیستم به سرورهای گوگل و جمنای و سلامت رله محلی را تست می‌کند.\n\n\
۲) چه ربطی به Antigravity و اتصال شما دارد؟\n\
نشان می‌دهد آیا مشکل از اینترنت و DNS است یا رله روی پورت 53 توسط برنامه دیگری اشغال شده، یا گواهی TLS با مشکل روبه‌رو شده است.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• هیچ تغییری روی سیستم اعمال نمی‌شود (فقط بررسی و تست).\n\
• دسترسی به دامنه‌های gemini.google.com و aistudio.google.com و وضعیت پورت 53 بررسی می‌شود.\n\
• تداخل احتمالی پردازش‌های دیگر روی پورت 53 یا ورودی‌های قدیمی hosts و وضعیت آخرین اجرای مدل گزارش می‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
وقتی برنامه خطای اتصال می‌دهد و می‌خواهید دقیق بفهمید کدام لایه (DNS، پورت 53، TLS یا حساب گوگل) مشکل دارد.",
        guide_en: "1) What Is This?\n\
A live non-destructive network probe testing DNS, TLS certificates, port 53, and endpoint reachability.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
Pinpoints whether failures come from port 53 conflicts, TLS interception, stale hosts entries, or upstream reachability.\n\n\
3) What Happens When Executed?\n\
• Read-only test (makes zero system modifications).\n\
• Probes gemini.google.com, aistudio.google.com, local relay health, NRPT, hosts, and port 53 owners.\n\n\
4) When to Use It?\n\
Whenever Antigravity fails to connect and you want to see which network layer is failing.",
    },
    OptionSpec {
        cmd: "doctor-fix",
        is_info_only: false,
        list_fa: "۷. عیب‌یاب و تعمیر خودکار (Auto-Doctor)",
        list_en: "7. Auto-Doctor Check & Safe Self-Repair",
        title_fa: "تحلیل خودکار خطاها و اجرای تعمیرات ایمن با پشتیبان‌گیری",
        title_en: "Auto-Doctor: Analyze System & Apply Safe Repairs",
        guide_fa: "۱) این گزینه چیست؟\n\
موتور هوشمند عیب‌یابی و تعمیر خودکار برنامه که ایرادهای پیکربندی را پیدا کرده و اصلاحات ایمن را خودکار اعمال می‌کند.\n\n\
۲) چه ربطی به Antigravity و اتصال شما دارد؟\n\
گاهی به دلیل قطع ناگهانی برق، آپدیت ناقص یا باقی ماندن تنظیمات قدیمی از ابزارهای دیگر در فایل hosts یا مسیرهای دستی، اتصال دچار اختلال می‌شود. Auto-Doctor این موارد را پیدا و ترمیم می‌کند.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• تمام اجزای سرویس، فایل hosts، مسیرهای ذخیره‌شده و فایل‌های برنامه تحلیل می‌شوند.\n\
• اصلاحات ایمن (همراه با گرفتن نسخه پشتیبان قبل از تغییر) به صورت خودکار اعمال می‌شوند؛ مثلا پاک‌سازی بلوک‌های خراب یا تکراری.\n\n\
۴) چه زمانی استفاده کنید؟\n\
وقتی اتصال قبلاً کار می‌کرده اما ناگهان خراب شده یا در تست اتصال خطایی مشاهده کرده‌اید.",
        guide_en: "1) What Is This?\n\
An automated diagnostic and safe-repair engine that detects broken states and fixes them with backups.\n\n\
2) How Does It Relate to Antigravity & Your Connection?\n\
Resolves leftover stale hosts blocks, broken manual paths, or half-applied configurations from prior versions or crashes.\n\n\
3) What Happens When Executed?\n\
• Audits service health, hosts blocks, installation targets, and saved paths.\n\
• Applies safe automated fixes (--fix) while backing up affected files first.\n\n\
4) When to Use It?\n\
When things previously worked and stopped working, or when Diagnostics flags configuration conflicts.",
    },
    OptionSpec {
        cmd: "report",
        is_info_only: false,
        list_fa: "۸. ذخیره گزارش عیب‌یابی (Export JSON)",
        list_en: "8. Export Diagnostic Report (JSON)",
        title_fa: "ذخیره فایل گزارش عیب‌یابی محلی در قالب JSON (بدون ذخیره توکن یا چت)",
        title_en: "Save Local Diagnostic JSON Report (Privacy-Safe)",
        guide_fa: "۱) این گزینه چیست؟\n\
گزارش فنی کامل از وضعیت شبکه، سرویس‌ها و فایل‌های برنامه را در یک فایل JSON روی کامپیوتر شما ذخیره می‌کند.\n\n\
۲) چه ربطی به Antigravity و حریم خصوصی شما دارد؟\n\
برای بررسی دقیق‌تر مشکلات فنی یا ارسال گزارش باگ بسیار مفید است. هیچ محتوای چت، رمز عبور یا توکن احراز هویت در این فایل ذخیره نمی‌شود.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• هیچ تغییری در شبکه یا فایل‌های Antigravity نمی‌دهد.\n\
• داده‌های تشخیصی جمع‌آوری شده و مسیر دقیق فایل JSON ذخیره‌شده در خروجی پایین نمایش داده می‌شود.\n\n\
۴) چه زمانی استفاده کنید؟\n\
زمانی که مشکل حل نشده و می‌خواهید گزارش فنی دقیق را بررسی کنید یا برای پشتیبانی بفرستید.",
        guide_en: "1) What Is This?\n\
Saves a structured local JSON snapshot of system diagnostics and network health.\n\n\
2) How Does It Relate to Antigravity & Privacy?\n\
Useful for troubleshooting or bug reports. Chat histories, passwords, and auth tokens are NEVER included.\n\n\
3) What Happens When Executed?\n\
• Makes zero system changes.\n\
• Writes a local JSON report file and prints its exact file path in the output box below.\n\n\
4) When to Use It?\n\
When you need a shareable technical snapshot to diagnose a persistent issue.",
    },
    OptionSpec {
        cmd: "rollback",
        is_info_only: false,
        list_fa: "۹. غیرفعال‌سازی و بازگشت ایمن (Rollback)",
        list_en: "9. Disable & Safe Rollback",
        title_fa: "بازگرداندن کامل فایل‌ها، سرویس SmartDNS، قوانین NRPT و TCP به حالت اولیه",
        title_en: "Full Safe Rollback: Restore Files, NRPT, SmartDNS & TCP",
        guide_fa: "۱) این گزینه چیست؟\n\
کل تغییرات اعمال‌شده توسط برنامه را به صورت تمیز و کامل به حالت اولیه قبل از نصب برمی‌گرداند.\n\n\
۲) چه ربطی به Antigravity و سیستم شما دارد؟\n\
اگر دیگر نیازی به SmartDNS ندارید، می‌خواهید از VPN معمولی استفاده کنید یا می‌خواهید برنامه را کاملاً از ویندوز پاک کنید، این گزینه سیستم را دقیقاً به وضعیت کارخانه برمی‌گرداند.\n\n\
۳) اگر اجرا شود دقیقاً چه اتفاقی می‌افتد؟\n\
• فایل‌های اصلی Antigravity از نسخه پشتیبان دقیق بازگردانی می‌شوند (در صورت باز بودن Antigravity ابتدا بخواهید آن را ببندید).\n\
• قوانین NRPT و ورودی‌های ایجادشده در فایل hosts حذف می‌شوند.\n\
• سرویس رله محلی SmartDNS متوقف و حذف می‌گردد.\n\
• تنظیمات TCP ویندوز از اسنپ‌شات ذخیره‌شده به حالت اول برگردانده می‌شوند.\n\n\
۴) چه زمانی استفاده کنید؟\n\
هر زمان خواستید برنامه را کامل غیرفعال کنید یا پیش از حذف کامل فایل اجرایی از سیستم.",
        guide_en: "1) What Is This?\n\
Cleanly undoes every change made by this utility and restores your PC to its original state.\n\n\
2) How Does It Relate to Antigravity & Your System?\n\
Ensures zero leftover DNS rules, services, or patched files if you switch to a VPN or uninstall the app.\n\n\
3) What Happens When Executed?\n\
• Restores original Antigravity files from verified backups (close Antigravity first).\n\
• Removes NRPT rules and owned hosts entries.\n\
• Stops & removes the SmartDNS relay service and restores original Windows TCP settings.\n\n\
4) When to Use It?\n\
Whenever you want to completely disable the tool or revert all changes safely.",
    },
    OptionSpec {
        cmd: "guide",
        is_info_only: true,
        list_fa: "۱۰. راهنمای ۳ خطای حساب گوگل (مهم)",
        list_en: "10. Guide: 3 Google Account Errors (Not Network)",
        title_fa: "توضیح ۳ خطایی که مربوط به حساب گوگل هستند نه این برنامه",
        title_en: "3 Google Account Errors (Not Network/SmartDNS Issues)",
        guide_fa: "۱) این بخش چیست؟\n\
راهنمای تشخیص خطاهایی است که حتی پس از اتصال موفق به سرورهای گوگل ممکن است داخل Antigravity ببینید.\n\n\
۲) چه ربطی به SmartDNS و این برنامه دارد؟\n\
اگر هر یک از خطاهای زیر را در Antigravity می‌بینید، یعنی اتصال شبکه و SmartDNS با موفقیت کار کرده و پاسخ از سرور گوگل آمده است؛ محدودیت از سمت حساب گوگل شماست نه شبکه:\n\n\
۳) لیست ۳ خطای رایج حساب گوگل:\n\
• خطای #3501 / You do not have a valid license / SUBSCRIPTION_REQUIRED:\n\
  حساب گوگل شما مجوز یا اشتراک فعال برای سرویس مورد نظر ندارد. اشتراک را بررسی کنید یا با حساب گوگل دیگری وارد شوید.\n\n\
• خطای Verification Required / not eligible for Gemini Code Assist:\n\
  گوگل برای این حساب تأیید هویت یا محدودیت حساب اعمال کرده است. تأیید حساب را تکمیل کنید یا حساب دیگری جایگزین کنید.\n\n\
• خطای Quota exceeded / Rate limit exceeded:\n\
  سهمیه درخواست مدل انتخاب‌شده تمام شده است. تا بازنشانی سهمیه صبر کنید یا مدل دیگری را در Antigravity انتخاب نمایید.\n\n\
۴) با کلیک روی دکمه اجرا، خلاصه این راهنما در کادر پایین نمایش داده می‌شود (هیچ تغییری روی سیستم نمی‌دهد).",
        guide_en: "1) What Is This?\n\
A quick diagnostic reference for account-level errors returned directly by Google.\n\n\
2) How Does It Relate to SmartDNS & This App?\n\
If you see any of the errors below, your SmartDNS/patch connection is ALREADY working — the block is on your signed-in Google account:\n\n\
3) The 3 Google Account Errors:\n\
• #3501 / You do not have a valid license / SUBSCRIPTION_REQUIRED:\n\
  Your Google account lacks an active product license. Check subscription or sign in with another Google account.\n\n\
• Verification Required / not eligible for Gemini Code Assist:\n\
  Google requires account verification or restricted that specific account. Complete verification or switch accounts.\n\n\
• Quota exceeded / Rate limit exceeded:\n\
  Request quota for the selected model is exhausted. Wait for quota reset or switch models.\n\n\
4) Clicking the action button prints this reference cleanly below without changing any system files.",
    },
];

struct CommandResult {
    command: String,
    ok: bool,
    exit_code: i32,
    output: String,
}

struct UiState {
    lang: UiLang,
    selected_idx: usize,
    busy: bool,
    last_output: String,
    hwnd: HWND,
    h_header_title: HWND,
    h_header_sub: HWND,
    h_btn_refresh: HWND,
    h_btn_lang: HWND,
    h_btn_exit: HWND,
    h_list_label: HWND,
    h_list_options: HWND,
    h_guide_title: HWND,
    h_guide_edit: HWND,
    h_btn_run_selected: HWND,
    h_btn_quick_unlock: HWND,
    h_btn_quick_rollback: HWND,
    h_out_label: HWND,
    h_status_badge: HWND,
    h_btn_copy: HWND,
    h_btn_clear: HWND,
    h_out_edit: HWND,
    font_title: HFONT,
    font_bold: HFONT,
    font_ui: HFONT,
    font_mono: HFONT,
    brush_bg: HBRUSH,
    brush_card: HBRUSH,
    brush_console: HBRUSH,
}

thread_local! {
    static UI_STATE: RefCell<Option<UiState>> = const { RefCell::new(None) };
}

fn set_win_text(hwnd: HWND, text: &str) {
    let w = wide(&to_crlf(text));
    unsafe {
        SetWindowTextW(hwnd, w.as_ptr());
    }
}

fn create_font(height: i32, weight: i32, face: &str) -> HFONT {
    let w = wide(face);
    unsafe {
        CreateFontW(
            height,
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

fn layout_controls(state: &UiState) {
    let mut rc = Rect {
        left: 0,
        top: 0,
        right: 1120,
        bottom: 760,
    };
    unsafe {
        GetClientRect(state.hwnd, &mut rc);
    }
    let w = (rc.right - rc.left).max(600);
    let h = (rc.bottom - rc.top).max(500);

    let pad = 16;
    let header_h = 56;
    let top_y = pad;

    // Header row
    let btn_exit_w = 90;
    let btn_lang_w = 135;
    let btn_refresh_w = 155;
    let gap = 8;

    let mut rx = w - pad - btn_exit_w;
    unsafe {
        MoveWindow(state.h_btn_exit, rx, top_y + 8, btn_exit_w, 34, 1);
        rx -= gap + btn_lang_w;
        MoveWindow(state.h_btn_lang, rx, top_y + 8, btn_lang_w, 34, 1);
        rx -= gap + btn_refresh_w;
        MoveWindow(state.h_btn_refresh, rx, top_y + 8, btn_refresh_w, 34, 1);

        let title_w = (rx - pad - 12).max(200);
        MoveWindow(state.h_header_title, pad, top_y, title_w, 26, 1);
        MoveWindow(state.h_header_sub, pad, top_y + 28, title_w, 22, 1);
    }

    let body_y = top_y + header_h + 8;
    let footer_h = 225;
    let mid_h = (h - body_y - footer_h - pad * 2).max(220);

    let left_w = ((w - pad * 3) as f32 * 0.34).round() as i32;
    let left_w = left_w.clamp(290, 400);
    let right_x = pad * 2 + left_w;
    let right_w = (w - right_x - pad).max(320);

    unsafe {
        // Left options list
        MoveWindow(state.h_list_label, pad, body_y, left_w, 22, 1);
        MoveWindow(
            state.h_list_options,
            pad,
            body_y + 26,
            left_w,
            mid_h - 26,
            1,
        );

        // Right guide panel + action buttons
        MoveWindow(state.h_guide_title, right_x, body_y, right_w, 24, 1);
        let action_row_h = 38;
        let guide_h = (mid_h - 28 - action_row_h - 10).max(120);
        MoveWindow(state.h_guide_edit, right_x, body_y + 28, right_w, guide_h, 1);

        let btn_y = body_y + 28 + guide_h + 10;
        let quick_w = 150;
        let run_w = (right_w - quick_w * 2 - gap * 2).max(170);
        MoveWindow(state.h_btn_run_selected, right_x, btn_y, run_w, 36, 1);
        MoveWindow(
            state.h_btn_quick_unlock,
            right_x + run_w + gap,
            btn_y,
            quick_w,
            36,
            1,
        );
        MoveWindow(
            state.h_btn_quick_rollback,
            right_x + run_w + gap * 2 + quick_w,
            btn_y,
            quick_w,
            36,
            1,
        );

        // Bottom output area
        let out_y = body_y + mid_h + 12;
        let copy_w = 115;
        let clear_w = 95;
        MoveWindow(state.h_btn_clear, w - pad - clear_w, out_y, clear_w, 28, 1);
        MoveWindow(
            state.h_btn_copy,
            w - pad - clear_w - gap - copy_w,
            out_y,
            copy_w,
            28,
            1,
        );
        let badge_w = 240;
        let badge_x = w - pad - clear_w - gap - copy_w - gap - badge_w;
        MoveWindow(state.h_status_badge, badge_x, out_y + 4, badge_w, 22, 1);
        MoveWindow(
            state.h_out_label,
            pad,
            out_y + 4,
            (badge_x - pad - 8).max(120),
            22,
            1,
        );
        MoveWindow(
            state.h_out_edit,
            pad,
            out_y + 34,
            w - pad * 2,
            (h - out_y - 34 - pad).max(110),
            1,
        );
    }
}

fn populate_list(state: &UiState) {
    unsafe {
        SendMessageW(state.h_list_options, LB_RESETCONTENT, 0, 0);
        for opt in OPTIONS {
            let label = match state.lang {
                UiLang::Fa => opt.list_fa,
                UiLang::En => opt.list_en,
            };
            let w = wide(label);
            SendMessageW(state.h_list_options, LB_ADDSTRING, 0, w.as_ptr() as isize);
        }
        SendMessageW(state.h_list_options, LB_SETCURSEL, state.selected_idx, 0);
    }
}

fn refresh_texts(state: &UiState) {
    let fa = state.lang == UiLang::Fa;
    set_win_text(
        state.hwnd,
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
        state.h_header_title,
        if fa {
            concat!(
                "مرکز کنترل ویندوزی آنتی‌گراویتی اسمارت‌دی‌ان‌اس  v",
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
        state.h_header_sub,
        if fa {
            "پنجره بومی ویندوز (بدون مرورگر) — راهنمای کامل هر گزینه پیش از اجرا"
        } else {
            "Native Windows Desktop UI (No Browser) — Full Guide for Every Option"
        },
    );
    set_win_text(
        state.h_btn_refresh,
        if fa {
            "بررسی وضعیت (Status)"
        } else {
            "Refresh Status"
        },
    );
    set_win_text(
        state.h_btn_lang,
        if fa {
            "English / فارسی"
        } else {
            "فارسی / English"
        },
    );
    set_win_text(state.h_btn_exit, if fa { "خروج" } else { "Exit" });
    set_win_text(
        state.h_list_label,
        if fa {
            "فهرست گزینه‌ها (برای دیدن توضیح کلیک کنید):"
        } else {
            "Options List (Select an item to read full details):"
        },
    );
    set_win_text(
        state.h_btn_quick_unlock,
        if fa {
            "فعال‌سازی سریع"
        } else {
            "Quick Unlock"
        },
    );
    set_win_text(
        state.h_btn_quick_rollback,
        if fa {
            "بازگشت ایمن"
        } else {
            "Safe Rollback"
        },
    );
    set_win_text(
        state.h_out_label,
        if fa {
            "خروجی زنده موتور برنامه:"
        } else {
            "Live Engine Output:"
        },
    );
    set_win_text(state.h_btn_copy, if fa { "کپی خروجی" } else { "Copy Output" });
    set_win_text(state.h_btn_clear, if fa { "پاک کردن" } else { "Clear" });

    populate_list(state);
    update_selected_guide(state);
    update_busy_ui(state);
}

fn update_selected_guide(state: &UiState) {
    let opt = &OPTIONS[state.selected_idx.min(OPTIONS.len() - 1)];
    let fa = state.lang == UiLang::Fa;
    set_win_text(state.h_guide_title, if fa { opt.title_fa } else { opt.title_en });
    set_win_text(state.h_guide_edit, if fa { opt.guide_fa } else { opt.guide_en });
    unsafe {
        SendMessageW(state.h_guide_edit, EM_SETSEL, 0, 0);
        SendMessageW(state.h_guide_edit, EM_SCROLLCARET, 0, 0);
    }
    set_win_text(
        state.h_btn_run_selected,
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

fn update_busy_ui(state: &UiState) {
    let enable = if state.busy { 0 } else { 1 };
    unsafe {
        EnableWindow(state.h_btn_run_selected, enable);
        EnableWindow(state.h_btn_quick_unlock, enable);
        EnableWindow(state.h_btn_quick_rollback, enable);
        EnableWindow(state.h_btn_refresh, enable);
        EnableWindow(state.h_list_options, enable);
    }
    let fa = state.lang == UiLang::Fa;
    set_win_text(
        state.h_status_badge,
        if state.busy {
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
}

fn set_output(state: &mut UiState, text: &str) {
    state.last_output = text.to_owned();
    set_win_text(state.h_out_edit, text);
}

fn trigger_command(state: &mut UiState, cmd: &str) {
    if state.busy {
        return;
    }

    if cmd == "guide" {
        let opt = &OPTIONS[OPTIONS.len() - 1];
        let text = match state.lang {
            UiLang::Fa => opt.guide_fa,
            UiLang::En => opt.guide_en,
        };
        set_output(state, text);
        return;
    }

    state.busy = true;
    update_busy_ui(state);

    let running_msg = match state.lang {
        UiLang::Fa => format!("> در حال اجرای دستور: {cmd} ...\nلطفاً چند لحظه صبر کنید..."),
        UiLang::En => format!("> Running: {cmd} ...\nPlease wait..."),
    };
    set_output(state, &running_msg);

    let hwnd_val = state.hwnd as usize;
    let cmd_owned = cmd.to_owned();
    let lang_arg = match state.lang {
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

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w_param: usize, l_param: isize) -> isize {
    match msg {
        WM_CREATE => {
            let h_instance = GetModuleHandleW(null());
            let font_title = create_font(-20, FW_BOLD, "Segoe UI");
            let font_bold = create_font(-15, FW_SEMIBOLD, "Segoe UI");
            let font_ui = create_font(-15, FW_NORMAL, "Segoe UI");
            let font_mono = create_font(-14, FW_NORMAL, "Consolas");

            let brush_bg = CreateSolidBrush(rgb(243, 246, 250));
            let brush_card = CreateSolidBrush(rgb(255, 255, 255));
            let brush_console = CreateSolidBrush(rgb(15, 23, 42));

            let h_header_title = create_child(
                0,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                ID_HEADER_TITLE,
                h_instance,
            );
            let h_header_sub = create_child(
                0,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                ID_HEADER_SUB,
                h_instance,
            );
            let h_btn_refresh = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                hwnd,
                ID_BTN_REFRESH,
                h_instance,
            );
            let h_btn_lang = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                hwnd,
                ID_BTN_LANG,
                h_instance,
            );
            let h_btn_exit = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                hwnd,
                ID_BTN_EXIT,
                h_instance,
            );
            let h_list_label = create_child(
                0,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                ID_LIST_LABEL,
                h_instance,
            );
            let h_list_options = create_child(
                WS_EX_CLIENTEDGE,
                "LISTBOX",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT,
                hwnd,
                ID_LIST_OPTIONS,
                h_instance,
            );
            let h_guide_title = create_child(
                0,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                ID_GUIDE_TITLE,
                h_instance,
            );
            let h_guide_edit = create_child(
                WS_EX_CLIENTEDGE,
                "EDIT",
                "",
                WS_CHILD
                    | WS_VISIBLE
                    | WS_VSCROLL
                    | ES_LEFT
                    | ES_MULTILINE
                    | ES_AUTOVSCROLL
                    | ES_READONLY,
                hwnd,
                ID_GUIDE_EDIT,
                h_instance,
            );
            let h_btn_run_selected = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON,
                hwnd,
                ID_BTN_RUN_SELECTED,
                h_instance,
            );
            let h_btn_quick_unlock = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                hwnd,
                ID_BTN_QUICK_UNLOCK,
                h_instance,
            );
            let h_btn_quick_rollback = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                hwnd,
                ID_BTN_QUICK_ROLLBACK,
                h_instance,
            );
            let h_out_label = create_child(
                0,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                ID_OUT_LABEL,
                h_instance,
            );
            let h_status_badge = create_child(
                0,
                "STATIC",
                "",
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                hwnd,
                ID_STATUS_BADGE,
                h_instance,
            );
            let h_btn_copy = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                hwnd,
                ID_BTN_COPY,
                h_instance,
            );
            let h_btn_clear = create_child(
                0,
                "BUTTON",
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                hwnd,
                ID_BTN_CLEAR,
                h_instance,
            );
            let h_out_edit = create_child(
                WS_EX_CLIENTEDGE,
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
            set_font(h_btn_refresh, font_ui);
            set_font(h_btn_lang, font_ui);
            set_font(h_btn_exit, font_ui);
            set_font(h_list_label, font_bold);
            set_font(h_list_options, font_ui);
            set_font(h_guide_title, font_bold);
            set_font(h_guide_edit, font_ui);
            set_font(h_btn_run_selected, font_bold);
            set_font(h_btn_quick_unlock, font_ui);
            set_font(h_btn_quick_rollback, font_ui);
            set_font(h_out_label, font_bold);
            set_font(h_status_badge, font_ui);
            set_font(h_btn_copy, font_ui);
            set_font(h_btn_clear, font_ui);
            set_font(h_out_edit, font_mono);

            SendMessageW(h_guide_edit, EM_LIMITTEXT, 0, 0);
            SendMessageW(h_out_edit, EM_LIMITTEXT, 0, 0);
            apply_margins(h_guide_edit, 12);
            apply_margins(h_out_edit, 12);

            let initial_lang = match crate::i18n::current() {
                crate::i18n::Lang::En => UiLang::En,
                crate::i18n::Lang::Fa => UiLang::Fa,
            };

            let mut state = UiState {
                lang: initial_lang,
                selected_idx: 0,
                busy: false,
                last_output: String::new(),
                hwnd,
                h_header_title,
                h_header_sub,
                h_btn_refresh,
                h_btn_lang,
                h_btn_exit,
                h_list_label,
                h_list_options,
                h_guide_title,
                h_guide_edit,
                h_btn_run_selected,
                h_btn_quick_unlock,
                h_btn_quick_rollback,
                h_out_label,
                h_status_badge,
                h_btn_copy,
                h_btn_clear,
                h_out_edit,
                font_title,
                font_bold,
                font_ui,
                font_mono,
                brush_bg,
                brush_card,
                brush_console,
            };
            refresh_texts(&state);
            layout_controls(&state);
            trigger_command(&mut state, "status");

            UI_STATE.with(|slot| {
                *slot.borrow_mut() = Some(state);
            });
            0
        }
        WM_GETMINMAXINFO => {
            let mmi = l_param as *mut MinMaxInfo;
            if !mmi.is_null() {
                (*mmi).pt_min_track_size = Point { x: 920, y: 640 };
            }
            0
        }
        WM_SIZE => {
            UI_STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    layout_controls(state);
                }
            });
            0
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            let ctrl = l_param as HWND;
            let hdc = w_param as HDC;
            let mut custom_brush: HBRUSH = null_mut();
            UI_STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    if ctrl == state.h_out_edit {
                        SetTextColor(hdc, rgb(226, 232, 240));
                        SetBkColor(hdc, rgb(15, 23, 42));
                        custom_brush = state.brush_console;
                    } else if ctrl == state.h_guide_edit || ctrl == state.h_list_options {
                        SetTextColor(hdc, rgb(15, 23, 42));
                        SetBkColor(hdc, rgb(255, 255, 255));
                        custom_brush = state.brush_card;
                    } else {
                        SetTextColor(
                            hdc,
                            if ctrl == state.h_header_sub || ctrl == state.h_status_badge {
                                rgb(71, 85, 105)
                            } else {
                                rgb(15, 23, 42)
                            },
                        );
                        SetBkColor(hdc, rgb(243, 246, 250));
                        custom_brush = state.brush_bg;
                    }
                }
            });
            if !custom_brush.is_null() {
                custom_brush as isize
            } else {
                DefWindowProcW(hwnd, msg, w_param, l_param)
            }
        }
        WM_COMMAND => {
            let id = w_param & 0xFFFF;
            let code = ((w_param >> 16) & 0xFFFF) as u16;
            let mut should_exit = false;
            UI_STATE.with(|slot| {
                let mut borrow = slot.borrow_mut();
                let Some(state) = borrow.as_mut() else {
                    return;
                };
                match id {
                    ID_LIST_OPTIONS => {
                        if code == LBN_SELCHANGE || code == LBN_DBLCLK {
                            let sel = SendMessageW(state.h_list_options, LB_GETCURSEL, 0, 0);
                            if sel >= 0 && (sel as usize) < OPTIONS.len() {
                                state.selected_idx = sel as usize;
                                update_selected_guide(state);
                            }
                        }
                    }
                    ID_BTN_LANG => {
                        state.lang = match state.lang {
                            UiLang::Fa => UiLang::En,
                            UiLang::En => UiLang::Fa,
                        };
                        refresh_texts(state);
                    }
                    ID_BTN_REFRESH => {
                        trigger_command(state, "status");
                    }
                    ID_BTN_RUN_SELECTED => {
                        let cmd = OPTIONS[state.selected_idx.min(OPTIONS.len() - 1)].cmd;
                        trigger_command(state, cmd);
                    }
                    ID_BTN_QUICK_UNLOCK => {
                        state.selected_idx = 1;
                        SendMessageW(state.h_list_options, LB_SETCURSEL, 1, 0);
                        update_selected_guide(state);
                        trigger_command(state, "unlock");
                    }
                    ID_BTN_QUICK_ROLLBACK => {
                        state.selected_idx = 8;
                        SendMessageW(state.h_list_options, LB_SETCURSEL, 8, 0);
                        update_selected_guide(state);
                        trigger_command(state, "rollback");
                    }
                    ID_BTN_COPY => {
                        copy_text_to_clipboard(state.hwnd, &state.last_output);
                        let badge = match state.lang {
                            UiLang::Fa => "وضعیت: متن در کلیپ‌بورد کپی شد",
                            UiLang::En => "Status: Copied to clipboard",
                        };
                        set_win_text(state.h_status_badge, badge);
                    }
                    ID_BTN_CLEAR => {
                        set_output(state, "");
                    }
                    ID_BTN_EXIT => {
                        should_exit = true;
                    }
                    _ => {}
                }
            });
            if should_exit {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_APP_CMD_DONE => {
            if l_param != 0 {
                let result = Box::from_raw(l_param as *mut CommandResult);
                UI_STATE.with(|slot| {
                    let mut borrow = slot.borrow_mut();
                    if let Some(state) = borrow.as_mut() {
                        state.busy = false;
                        update_busy_ui(state);
                        let header = if result.ok {
                            format!("[OK: {}]", result.command)
                        } else {
                            format!("[Exit {}: {}]", result.exit_code, result.command)
                        };
                        let text = format!("{header}\n\n{}", result.output);
                        set_output(state, &text);
                    }
                });
            }
            0
        }
        WM_DESTROY => {
            UI_STATE.with(|slot| {
                if let Some(state) = slot.borrow_mut().take() {
                    DeleteObject(state.font_title);
                    DeleteObject(state.font_bold);
                    DeleteObject(state.font_ui);
                    DeleteObject(state.font_mono);
                    DeleteObject(state.brush_bg);
                    DeleteObject(state.brush_card);
                    DeleteObject(state.brush_console);
                }
            });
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

        let h_instance = GetModuleHandleW(null());
        let class_name = wide("AntigravitySmartDnsDesktopWindow");

        let mut icon = LoadIconW(h_instance, 1 as *const u16);
        if icon.is_null() {
            icon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        let cursor = LoadCursorW(null_mut(), IDC_ARROW);
        let bg_brush = CreateSolidBrush(rgb(243, 246, 250));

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
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1140,
            780,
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

        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        DeleteObject(bg_brush);
    }
}
