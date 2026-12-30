// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-timeshift store CLI — Merkle-verified system-state snapshots.
//!
//! Companion to the shipped `sigmaos-timeshift` bash tool: this binary uses
//! the Rust `SystemSnapshotManager`/`MerkleSnapshotStorage` engine, which
//! captures /etc state files into content-addressed, integrity-verified
//! snapshots.
//!
//! Commands:
//!   create <name> [description]   Capture system state into a snapshot
//!   list                          List snapshots (id, name, size, time)
//!   restore <id> [--out FILE]     Verify + extract payload
//!   delete <id>                   Remove a snapshot
//!   info                          Show store location + snapshot count
//!
//! Store path: $SIGMAOS_SNAPSHOT_STORE, else
//! $XDG_DATA_HOME/sigmaos/timeshift-store, else ~/.local/share/sigmaos/timeshift-store.

use sigmaos_timeshift::snapshot::{MerkleSnapshotStorage, SnapshotConfig, SystemSnapshotManager};
use std::path::PathBuf;
use std::process::exit;

fn store_path() -> PathBuf {
    if let Some(p) = std::env::var_os("SIGMAOS_SNAPSHOT_STORE") {
        return PathBuf::from(p);
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(xdg).join("sigmaos/timeshift-store");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/share/sigmaos/timeshift-store");
    }
    PathBuf::from("/tmp/sigmaos-timeshift-store")
}

fn manager() -> SystemSnapshotManager {
    let config = SnapshotConfig::default();
    let storage = Box::new(MerkleSnapshotStorage::new(
        store_path().to_string_lossy().into_owned(),
        config.clone(),
    ));
    SystemSnapshotManager::new(storage, config)
}

fn usage() -> ! {
    eprintln!("Usage: sigmaos_timeshift <command> [args]");
    eprintln!("Commands: create list restore delete info");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            println!("Usage: sigmaos_timeshift <command> [args]");
            println!("Commands: create list restore delete info");
            return;
        }
        "-V" | "--version" => {
            println!("sigmaos-timeshift {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        _ => {}
    }
    let mut mgr = manager();

    match args[0].as_str() {
        "create" => {
            let name = args.get(1).map(String::as_str).unwrap_or_else(|| usage());
            let desc = args.get(2).cloned().unwrap_or_default();
            match mgr.create_snapshot(name.to_string(), desc) {
                Ok(r) => {
                    if r.success {
                        println!("created {}", r.snapshot_id.as_deref().unwrap_or("?"));
                    } else {
                        eprintln!("sigmaos-timeshift: {}", r.message);
                        exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("sigmaos-timeshift: {e:?}");
                    exit(1);
                }
            }
        }
        "list" => {
            let snaps = mgr.list_snapshots();
            if snaps.is_empty() {
                println!("(no snapshots in {})", store_path().display());
                return;
            }
            for s in snaps {
                println!(
                    "{}\t{}\t{}\t{}",
                    s.id,
                    s.name,
                    sigmaos_coreutils_size(s.size_bytes),
                    s.timestamp
                );
            }
        }
        "restore" => {
            let id = args.get(1).map(String::as_str).unwrap_or_else(|| usage());
            let out = args
                .iter()
                .position(|a| a == "--out")
                .and_then(|i| args.get(i + 1))
                .cloned();
            match mgr.restore_snapshot(id) {
                Ok(r) => {
                    if !r.success {
                        eprintln!("sigmaos-timeshift: {}", r.message);
                        exit(1);
                    }
                    match out {
                        Some(path) => {
                            if let Err(e) = std::fs::write(&path, &r.data) {
                                eprintln!("sigmaos-timeshift: cannot write {path}: {e}");
                                exit(1);
                            }
                            println!(
                                "restored {} -> {path} ({} bytes, verified)",
                                id,
                                r.data.len()
                            );
                        }
                        None => {
                            use std::io::Write;
                            let stdout = std::io::stdout();
                            let mut h = stdout.lock();
                            let _ = h.write_all(&r.data);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("sigmaos-timeshift: {e:?}");
                    exit(1);
                }
            }
        }
        "delete" => {
            let id = args.get(1).map(String::as_str).unwrap_or_else(|| usage());
            match mgr.delete_snapshot(id) {
                Ok(()) => println!("deleted {id}"),
                Err(e) => {
                    eprintln!("sigmaos-timeshift: {e:?}");
                    exit(1);
                }
            }
        }
        "info" => {
            println!("store: {}", store_path().display());
            println!("snapshots: {}", mgr.list_snapshots().len());
            println!("storage: {}", mgr.storage_name());
        }
        _ => usage(),
    }
}

fn sigmaos_coreutils_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB"];
    let mut s = bytes as f64;
    let mut u = 0;
    while s >= 1024.0 && u + 1 < UNITS.len() {
        s /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{s:.1} {}", UNITS[u])
    }
}
