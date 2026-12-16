mod core;
mod diagnostics;
mod doctor;
mod i18n;
mod model_status;
mod net;
mod system;
mod ui;
mod update_check;
#[cfg(not(windows))]
mod web_ui;
#[cfg(windows)]
mod win_ui;

fn print_help() {
    println!(
        "{} (v{})\n\
        Usage: antigravity-smartdns-desktop [COMMAND] [OPTIONS]\n\n\
        Commands:\n\
          ui            Launch the Native Windows Desktop Control Center (default when double-clicked)\n\
          cli           Launch the interactive terminal menu\n\
          unlock        Enable SmartDNS & patch application files\n\
          patch-files   Patch supported application files [optional path]\n\
          dns           Configure SmartDNS / NRPT split-DNS routing\n\
          tune          Optimize TCP network stack\n\
          diagnostics   Check DNS, TLS certificates, and HTTP reachability\n\
          doctor        Auto-diagnostics and safe self-repair [--json | --fix]\n\
          report        Save local diagnostic report as JSON [optional directory]\n\
          rollback      Disable SmartDNS and restore original backed-up settings\n\
          status        Display current system status and exit\n\n\
        Options:\n\
          --lang fa|en  Choose interface language (Persian or English)\n\
          -h, --help    Show this help message\n\
          -V, --version Show version information\n",
        "ANTIGRAVITY-SMARTDNS-DESKTOP",
        env!("CARGO_PKG_VERSION")
    );
}

fn strip_lang_flags(raw_args: &[String]) -> Vec<String> {
    let mut cleaned = Vec::with_capacity(raw_args.len());
    let mut idx = 0;
    while idx < raw_args.len() {
        let arg = &raw_args[idx];
        if (arg == "--lang" || arg == "-l") && idx + 1 < raw_args.len() {
            idx += 2;
            continue;
        }
        if arg.starts_with("--lang=") {
            idx += 1;
            continue;
        }
        cleaned.push(arg.clone());
        idx += 1;
    }
    cleaned
}

fn main() {
    #[cfg(any(windows, unix))]
    if let Err(error) = system::user_context::initialize() {
        eprintln!("Could not determine user profile: {error}");
        std::process::exit(1);
    }

    let raw_args: Vec<String> = system::env::args().collect();
    i18n::init_from_env_and_args(&raw_args);

    let raw_cmd = raw_args.get(1).map(String::as_str).unwrap_or("");

    #[cfg(windows)]
    if raw_cmd == system::windows_connect_launch::FLAG {
        let parameters = system::user_context::args_os().skip(2).collect::<Vec<_>>();
        if let Err(error) = system::windows_connect_launch::run(&parameters) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(target_os = "linux")]
    if raw_cmd == "--linux-dns-apply" {
        if raw_args.len() != 2 {
            std::process::exit(2);
        }
        if unsafe { libc::geteuid() } != 0 {
            std::process::exit(1);
        }
        if let Err(error) = net::apply_linux_dns_on_service_start() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(target_os = "macos")]
    if raw_cmd == "--endpoint-session" {
        if let Err(error) = core::endpoint_session::restore() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }

    if raw_cmd == system::FORWARDER_FLAG {
        net::detach_console();
        if let Err(e) = net::run_dns_relay() {
            net::log_fatal(&e);
            std::process::exit(1);
        }
        return;
    }

    let args = strip_lang_flags(&raw_args);
    let command = args.get(1).map(String::as_str).unwrap_or("");

    ui::init_terminal();

    if matches!(command, "-h" | "--help" | "help") {
        print_help();
        return;
    }

    if matches!(command, "-V" | "--version" | "version") {
        println!("antigravity-smartdns-desktop v{}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if command.is_empty() && args.len() > 1 {
        eprintln!("Too many arguments. See --help");
        std::process::exit(2);
    }

    if !matches!(
        command,
        "" | "ui"
            | "--ui"
            | "cli"
            | "--cli"
            | "status"
            | "diagnostics"
            | "doctor"
            | "report"
            | "unlock"
            | "patch-files"
            | "dns"
            | "rollback"
            | "restore"
            | "tune"
            | "--tune"
    ) {
        eprintln!("Unknown command: {command}");
        std::process::exit(2);
    }

    if args.len()
        > if matches!(
            command,
            "patch-files" | "rollback" | "restore" | "report" | "doctor"
        ) {
            3
        } else {
            2
        }
    {
        eprintln!("Too many arguments. See --help");
        std::process::exit(2);
    }

    // Default desktop launch: Native Windows Desktop UI (no web browser) or non-Windows fallback
    if matches!(command, "" | "ui" | "--ui") {
        system::ensure_admin();
        #[cfg(windows)]
        win_ui::run_windows_ui();
        #[cfg(not(windows))]
        web_ui::run_desktop_ui();
        return;
    }

    if command == "status" {
        ui::dashboard::print_dashboard();
        return;
    }

    if command == "doctor" {
        let option = args.get(2).map(String::as_str);
        let (json_output, apply_fixes) = match option {
            None => (false, false),
            Some("--json") => (true, false),
            Some("--fix") => (false, true),
            Some(other) => {
                eprintln!("Unknown doctor option: {other}. Use --json or --fix");
                std::process::exit(2);
            }
        };
        let ok = ui::menu::handle_doctor(json_output, apply_fixes);
        std::process::exit(if ok { 0 } else { 1 });
    }

    if command == "diagnostics" {
        let ok = ui::menu::handle_diagnostics();
        std::process::exit(if ok { 0 } else { 1 });
    }

    if command == "report" {
        let directory = args.get(2).map(std::path::Path::new);
        let ok = ui::menu::handle_save_diagnostics(directory);
        std::process::exit(if ok { 0 } else { 1 });
    }

    system::ensure_admin();

    if !system::check_single_instance() {
        eprintln!("Another bypass operation is already running.");
        std::process::exit(1);
    }

    let ok = match command {
        "unlock" => ui::menu::handle_unlock_all(),
        "patch-files" => ui::menu::handle_patch_files_only(),
        "dns" => ui::menu::handle_dns_only(),
        "rollback" | "restore" => ui::menu::handle_rollback(),
        "tune" | "--tune" => match net::socket::tune_os_network_stack() {
            Ok(logs) => {
                for log in logs {
                    println!("{log}");
                }
                println!("{}", net::socket::get_os_network_status());
                true
            }
            Err(e) => {
                eprintln!("{e}");
                false
            }
        },
        _ => {
            ui::run_app();
            true
        }
    };

    std::process::exit(if ok { 0 } else { 1 });
}
