// SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
// Copyright (c) 2026 Enyutech LLC (PSPackForge). Author: David Rodriguez.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use pspackforge_jb_host::config::{default_data_dir, HostConfig, HostMode};
use pspackforge_jb_host::host::JailbreakHostManager;
use pspackforge_jb_host::version_banner;

fn print_help() {
    println!(
        "{}\n\n\
         USAGE:\n\
         \x20 pspackforge-jb-host                           Launch native cross-platform desktop GUI\n\
         \x20 pspackforge-jb-host --version | -V            Print version, copyright & license banner\n\
         \x20 pspackforge-jb-host --help | -h               Print this help text\n\
         \x20 pspackforge-jb-host sync <autoloader|elnino|webkitty> [--data-dir DIR]\n\
         \x20 pspackforge-jb-host serve [--mode MODE] [--ip LAN_IP] [--dns-port 53] [--http-port 80] [--https-port 443] [--www-dir DIR] [--data-dir DIR]\n\
         \x20 pspackforge-jb-host send-elf --host IP [--port 9021] [--mode raw|payload-manager] <FILE>\n\
         \x20 pspackforge-jb-host send-elnino-installer --host IP [--port 9021] [--mode raw|payload-manager] [--http-port 80] [--ip LAN_IP] [--data-dir DIR]",
        version_banner()
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }

    match args[0].as_str() {
        "--version" | "-V" | "version" => {
            println!("{}", version_banner());
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "sync" | "serve" | "send-elf" | "send-elnino-installer" => {
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Failed initializing async runtime: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match rt.block_on(run_cli_subcommand(&args)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("Error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        other => {
            eprintln!("Unknown command or flag: {other}\n");
            print_help();
            ExitCode::FAILURE
        }
    }
}

async fn run_cli_subcommand(args: &[String]) -> Result<(), String> {
    println!("{}\n", version_banner());
    let mut data_dir = default_data_dir();
    let mut i = 1usize;

    match args[0].as_str() {
        "sync" => {
            let mode_arg = args
                .get(1)
                .ok_or_else(|| "Usage: pspackforge-jb-host sync <autoloader|elnino|webkitty>".to_string())?;
            let mode = HostMode::parse(mode_arg)
                .ok_or_else(|| format!("Invalid mode '{mode_arg}'. Use autoloader, elnino, or webkitty."))?;
            i = 2;
            while i < args.len() {
                if args[i] == "--data-dir" {
                    i += 1;
                    let val = args.get(i).ok_or("--data-dir requires a path")?;
                    data_dir = PathBuf::from(val);
                }
                i += 1;
            }
            let mgr = JailbreakHostManager::new(data_dir);
            let status = mgr.sync_mode(mode).await?;
            for line in &status.logs {
                println!("{line}");
            }
            Ok(())
        }
        "serve" => {
            let mut mode = HostMode::Autoloader;
            let mut ip: Option<String> = None;
            let mut dns_port: u16 = 53;
            let mut http_port: u16 = 80;
            let mut https_port: u16 = 443;
            let mut www_dir: Option<PathBuf> = None;

            while i < args.len() {
                match args[i].as_str() {
                    "--mode" => {
                        i += 1;
                        let val = args.get(i).ok_or("--mode requires a value")?;
                        mode = HostMode::parse(val)
                            .ok_or_else(|| format!("Invalid mode '{val}'"))?;
                    }
                    "--ip" => {
                        i += 1;
                        ip = Some(args.get(i).ok_or("--ip requires an IPv4 address")?.clone());
                    }
                    "--dns-port" => {
                        i += 1;
                        dns_port = args
                            .get(i)
                            .ok_or("--dns-port requires a port")?
                            .parse()
                            .map_err(|_| "Invalid --dns-port")?;
                    }
                    "--http-port" => {
                        i += 1;
                        http_port = args
                            .get(i)
                            .ok_or("--http-port requires a port")?
                            .parse()
                            .map_err(|_| "Invalid --http-port")?;
                    }
                    "--https-port" => {
                        i += 1;
                        https_port = args
                            .get(i)
                            .ok_or("--https-port requires a port")?
                            .parse()
                            .map_err(|_| "Invalid --https-port")?;
                    }
                    "--www-dir" => {
                        i += 1;
                        www_dir = Some(PathBuf::from(
                            args.get(i).ok_or("--www-dir requires a directory")?,
                        ));
                    }
                    "--data-dir" => {
                        i += 1;
                        data_dir = PathBuf::from(
                            args.get(i).ok_or("--data-dir requires a directory")?,
                        );
                    }
                    flag => return Err(format!("Unknown serve flag: {flag}")),
                }
                i += 1;
            }

            let mgr = Arc::new(JailbreakHostManager::new(data_dir));
            let cfg = HostConfig {
                host_mode: mode,
                ..HostConfig::default()
            };
            mgr.set_config(cfg).await?;
            let status = mgr.start(dns_port, http_port, https_port, ip, www_dir).await?;
            println!(
                "Listening: DNS :{}, HTTP :{}, HTTPS :{} (advertising {}) — press Ctrl+C to stop.",
                status.dns_port, status.http_port, status.https_port, status.lan_ip
            );
            let _ = tokio::signal::ctrl_c().await;
            println!("\nShutting down...");
            mgr.stop().await;
            Ok(())
        }
        "send-elf" => {
            let mut host = String::new();
            let mut port: u16 = 9021;
            let mut send_mode = "raw".to_string();
            let mut file: Option<PathBuf> = None;

            while i < args.len() {
                match args[i].as_str() {
                    "--host" => {
                        i += 1;
                        host = args.get(i).ok_or("--host requires an IP")?.clone();
                    }
                    "--port" => {
                        i += 1;
                        port = args
                            .get(i)
                            .ok_or("--port requires a port")?
                            .parse()
                            .map_err(|_| "Invalid --port")?;
                    }
                    "--mode" => {
                        i += 1;
                        send_mode = args.get(i).ok_or("--mode requires a value")?.clone();
                    }
                    val if !val.starts_with("--") && file.is_none() => {
                        file = Some(PathBuf::from(val));
                    }
                    other => return Err(format!("Unexpected argument: {other}")),
                }
                i += 1;
            }
            if host.trim().is_empty() {
                return Err("--host <IP> is required.".to_string());
            }
            let file_path = file.ok_or("Payload file path is required.")?;
            let mgr = JailbreakHostManager::new(data_dir);
            let msg = mgr
                .send_custom_payload(&send_mode, &host, port, &file_path)
                .await?;
            println!("{msg}");
            Ok(())
        }
        "send-elnino-installer" => {
            let mut host = String::new();
            let mut port: u16 = 9021;
            let mut send_mode = "raw".to_string();
            let mut http_port: u16 = 80;
            let mut ip: Option<String> = None;

            while i < args.len() {
                match args[i].as_str() {
                    "--host" => {
                        i += 1;
                        host = args.get(i).ok_or("--host requires an IP")?.clone();
                    }
                    "--port" => {
                        i += 1;
                        port = args
                            .get(i)
                            .ok_or("--port requires a port")?
                            .parse()
                            .map_err(|_| "Invalid --port")?;
                    }
                    "--mode" => {
                        i += 1;
                        send_mode = args.get(i).ok_or("--mode requires a value")?.clone();
                    }
                    "--http-port" => {
                        i += 1;
                        http_port = args
                            .get(i)
                            .ok_or("--http-port requires a port")?
                            .parse()
                            .map_err(|_| "Invalid --http-port")?;
                    }
                    "--ip" => {
                        i += 1;
                        ip = Some(args.get(i).ok_or("--ip requires an IPv4 address")?.clone());
                    }
                    "--data-dir" => {
                        i += 1;
                        data_dir = PathBuf::from(
                            args.get(i).ok_or("--data-dir requires a directory")?,
                        );
                    }
                    other => return Err(format!("Unexpected argument: {other}")),
                }
                i += 1;
            }
            if host.trim().is_empty() {
                return Err("--host <IP> is required.".to_string());
            }
            let mgr = Arc::new(JailbreakHostManager::new(data_dir));
            let cfg = HostConfig {
                host_mode: HostMode::Elnino,
                ..HostConfig::default()
            };
            mgr.set_config(cfg).await?;
            let status = mgr.start(1053, http_port, 8443, ip, None).await?;
            println!(
                "Serving ElNino offline bundle at http://{}:{}/pspf-offline ...",
                status.lan_ip, status.http_port
            );
            let msg = mgr
                .send_elnino_offline_installer_elf(&send_mode, &host, port)
                .await?;
            println!("{msg}");
            println!("Keeping offline bundle server open for 90s while PS5 caches files (Ctrl+C to stop)...");
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = tokio::time::sleep(std::time::Duration::from_secs(90)) => {}
            }
            mgr.stop().await;
            Ok(())
        }
        _ => unreachable!(),
    }
}
