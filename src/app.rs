use std::{cmp::Reverse, time::Instant};

use sysinfo::System;

use crate::{
    net::{self, ConnectRow},
    process::ProcessRow,
};

pub struct App {
    system: sysinfo::System,
    rows: Vec<ProcessRow>,
    connections: Vec<ConnectRow>,
    selected: usize,
    last_refresh: std::time::Instant,
    last_error: Option<String>,
}

impl App {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let mut app = Self {
            system: system,
            rows: Vec::new(),
            connections: Vec::new(),
            selected: 0,
            last_refresh: std::time::Instant::now(),
            last_error: None,
        };

        app.refresh();
        app
    }

    pub fn refresh(&mut self) {
        let selected_pid = self.selected_process().map(|p| p.pid_u32);
        self.system
            .refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        let mut rows: Vec<ProcessRow> = self
            .system
            .processes()
            .values()
            .map(|p| {
                let exe_path = p
                    .exe()
                    .map(|lamda_p| lamda_p.display().to_string())
                    .unwrap_or_else(|| "-".to_string());

                ProcessRow {
                    pid: p.pid().to_string(),
                    pid_u32: p.pid().as_u32(),
                    name: p.name().to_string_lossy().to_string(),
                    cpu: p.cpu_usage(),
                    memory_bytes: p.memory(),
                    exe_path: exe_path,
                }
            })
            .collect();

        rows.sort_by_key(|p| Reverse(p.memory_bytes));
        self.rows = rows;
        // refresh後も、できれば同じPIDを選択し続ける
        if let Some(pid) = selected_pid {
            if let Some(index) = self.rows.iter().position(|p| p.pid_u32 == pid) {
                self.selected = index;
            }
        }
        if self.selected >= self.rows.len() {
            self.selected = self.rows.len().saturating_sub(1);
        }

        self.refresh_connections_for_selected();
        self.last_refresh = Instant::now();
    }

    pub fn rows(&self) -> &[ProcessRow] {
        &self.rows
    }

    pub fn selected(&self) -> usize {
        self.selected
    }
    pub fn last_refresh(&self) -> std::time::Instant {
        self.last_refresh
    }

    pub fn selected_process(&self) -> Option<&ProcessRow> {
        self.rows.get(self.selected)
    }

    pub fn next(&mut self) {
        if self.rows.is_empty() {
            return;
        }
        self.selected = (self.selected + 1).min(self.rows.len() - 1);
    }

    pub fn previous(&mut self) {
        if self.rows.is_empty() {
            return;
        }
        self.selected = self.selected.saturating_sub(1);
    }

    fn refresh_connections_for_selected(&mut self) {
        self.connections.clear();
        self.last_error = None;

        let Some(pid) = self.selected_process().map(|p| p.pid_u32) else {
            return;
        };

        match net::get_connections_for_pid(pid) {
            Ok(conn) => {
                self.connections = conn;
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
            }
        }
    }
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn connections(&self) -> &[ConnectRow] {
        &self.connections
    }
}
