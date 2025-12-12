use anyhow::{Context, Result};
use chrono::Local;
use log::{debug, error, info, warn};
use std::fs::OpenOptions;
use std::io::Write;
use std::net::SocketAddr;
use std::path::Path;
use std::time::Duration;
use tokio;
use tokio_modbus::prelude::Reader;
use crate::types::{ConnectionConfig, ConnectionState, FunctionCode, ModbusConfig};

pub async fn establish_connection(config: &ModbusConfig) -> Result<tokio_modbus::client::Context> {
    const CONNECTION_TIMEOUT: Duration = Duration::from_secs(10);

    let ctx = match &config.connection {
        ConnectionConfig::Tcp(tcp_config) => {
            let socket_addr: SocketAddr = format!("{}:{}", tcp_config.server, tcp_config.port)
                .parse()
                .context("Invalid server address")?;

            tokio::time::timeout(
                CONNECTION_TIMEOUT,
                tokio_modbus::client::tcp::connect(socket_addr),
            )
            .await
            .context("Connection timeout")??
        }
        ConnectionConfig::Serial(serial_config) => {
            let parity = match serial_config.parity.to_lowercase().as_str() {
                "none" => tokio_serial::Parity::None,
                "odd" => tokio_serial::Parity::Odd,
                "even" => tokio_serial::Parity::Even,
                _ => tokio_serial::Parity::None,
            };

            let stop_bits = match serial_config.stop_bits {
                1 => tokio_serial::StopBits::One,
                2 => tokio_serial::StopBits::Two,
                _ => tokio_serial::StopBits::One,
            };

            let data_bits = match serial_config.data_bits {
                5 => tokio_serial::DataBits::Five,
                6 => tokio_serial::DataBits::Six,
                7 => tokio_serial::DataBits::Seven,
                8 => tokio_serial::DataBits::Eight,
                _ => tokio_serial::DataBits::Eight,
            };

            let flow_control = match serial_config.flow_control.to_lowercase().as_str() {
                "software" => tokio_serial::FlowControl::Software,
                "hardware" => tokio_serial::FlowControl::Hardware,
                _ => tokio_serial::FlowControl::None,
            };

            let builder = tokio_serial::new(&serial_config.port, serial_config.baud_rate)
                .parity(parity)
                .stop_bits(stop_bits)
                .data_bits(data_bits)
                .flow_control(flow_control);

            let serial_stream =
                tokio_serial::SerialStream::open(&builder).context("Failed to open serial port")?;

            debug!("Opened serial port: {}", serial_config.port);
            tokio_modbus::client::rtu::attach_slave(
                serial_stream,
                tokio_modbus::Slave(config.slave_id),
            )
        }
    };

    Ok(ctx)
}

// Task 1: Connection monitor - manages connection state
pub async fn connection_monitor_task(
    config: ModbusConfig,
    state_tx: tokio::sync::watch::Sender<ConnectionState>,
    mut reconnect_rx: tokio::sync::mpsc::Receiver<()>,
) {
    let mut retry_count = 0u32;
    const MAX_RETRY_DELAY: u64 = 60;

    loop {
        log_connection_attempt(&config);

        match establish_connection(&config).await {
            Ok(ctx) => {
                info!(
                    "✓ Connected! Reading {} defined registers",
                    config.registers.len()
                );
                retry_count = 0; // Reset retry count on successful connection
                let ctx_shared = std::sync::Arc::new(tokio::sync::Mutex::new(ctx));

                // Send connected state
                let _ = state_tx.send(ConnectionState::Connected(ctx_shared.clone()));

                // Wait for reconnection signal from data logger
                reconnect_rx.recv().await;
                warn!("Connection lost, initiating reconnection...");
                let _ = state_tx.send(ConnectionState::Disconnected);
            }
            Err(e) => {
                // Exponential backoff: 2^retry_count seconds, capped at MAX_RETRY_DELAY
                let delay = std::cmp::min(2u64.saturating_pow(retry_count), MAX_RETRY_DELAY);
                error!(
                    "✗ Connection failed: {}. Retrying in {} seconds...",
                    e, delay
                );

                let _ = state_tx.send(ConnectionState::Disconnected);
                tokio::time::sleep(Duration::from_secs(delay)).await;
                retry_count = retry_count.saturating_add(1);
            }
        }
    }
}

fn log_connection_attempt(config: &ModbusConfig) {
    match &config.connection {
        ConnectionConfig::Tcp(tcp_config) => {
            info!("Connecting to {}:{}...", tcp_config.server, tcp_config.port);
        }
        ConnectionConfig::Serial(serial_config) => {
            info!(
                "Connecting to {} at {} baud...",
                serial_config.port, serial_config.baud_rate
            );
        }
    }
}

async fn read_register_with_timeout(
    ctx: &mut tokio_modbus::client::Context,
    reg_def: &crate::types::RegisterDef,
) -> Result<Vec<u16>, String> {
    const READ_TIMEOUT: Duration = Duration::from_secs(2);
    let count = reg_def.reg_type.register_count();

    let read_future = async {
        match reg_def.function_code {
            FunctionCode::ReadHoldingRegisters => {
                ctx.read_holding_registers(reg_def.address, count).await
            }
            FunctionCode::ReadInputRegisters => {
                ctx.read_input_registers(reg_def.address, count).await
            }
            FunctionCode::ReadCoils => ctx.read_coils(reg_def.address, count).await.map(|result| {
                result.map(|bits| bits.iter().map(|b| if *b { 1u16 } else { 0u16 }).collect())
            }),
            FunctionCode::ReadDiscreteInputs => ctx
                .read_discrete_inputs(reg_def.address, count)
                .await
                .map(|result| {
                    result.map(|bits| bits.iter().map(|b| if *b { 1u16 } else { 0u16 }).collect())
                }),
        }
    };

    match tokio::time::timeout(READ_TIMEOUT, read_future).await {
        Ok(Ok(Ok(regs))) => Ok(regs),
        Ok(Ok(Err(e))) => Err(format!("Modbus exception: {:?}", e)),
        Ok(Err(e)) => Err(format!("IO error: {}", e)),
        Err(_) => Err("Read timeout".to_string()),
    }
}

// Task 2: Data logger - reads and logs data when connected
pub async fn data_logger_task(
    config: ModbusConfig,
    state_rx: tokio::sync::watch::Receiver<ConnectionState>,
    reconnect_tx: tokio::sync::mpsc::Sender<()>,
) -> Result<()> {
    // Write CSV header if file doesn't exist or is empty
    if !Path::new(&config.log_file).exists() || std::fs::metadata(&config.log_file)?.len() == 0 {
        let mut header = String::from("Timestamp");
        for reg_def in &config.registers {
            header.push_str(&format!(",{}", reg_def.name));
        }
        header.push('\n');
        append_to_log(&config.log_file, &header)?;
    }

    let mut interval = tokio::time::interval(Duration::from_millis(config.frequency_ms));
    let mut was_disconnected = true;

    loop {
        interval.tick().await;

        let current_state = state_rx.borrow().clone();

        match current_state {
            ConnectionState::Disconnected => {
                if !was_disconnected {
                    // Log disconnection once
                    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
                    let csv_line = format!("{},CONNECTION_ERROR\n", timestamp);

                    error!(
                        "[{}] Connection lost. Waiting for reconnection...",
                        timestamp
                    );
                    if let Err(e) = append_to_log(&config.log_file, &csv_line) {
                        error!("Error writing to log file: {}", e);
                    }
                    was_disconnected = true;
                }
                // Wait for connection to be restored
                continue;
            }
            ConnectionState::Connected(ctx_shared) => {
                if was_disconnected {
                    // Log reconnection
                    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
                    let csv_line = format!("{},CONNECTION_RESTORED\n", timestamp);

                    info!("[{}] Connection restored! Resuming logging...", timestamp);
                    if let Err(e) = append_to_log(&config.log_file, &csv_line) {
                        error!("Error writing to log file: {}", e);
                    }
                    was_disconnected = false;
                }

                // Read and log registers
                let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
                let mut values = Vec::new();
                let mut console_entries = Vec::new();

                let mut ctx_guard = ctx_shared.lock().await;

                let mut had_error = false;
                for reg_def in &config.registers {
                    match read_register_with_timeout(&mut *ctx_guard, reg_def).await {
                        Ok(registers) => {
                            let value = reg_def.reg_type.parse_value(&registers);
                            values.push(value.clone());
                            console_entries.push(format!("{} = {}", reg_def.name, value));
                        }
                        Err(e) => {
                            // Check if it's a connection error (IO error or timeout)
                            if e.contains("IO error") || e.contains("timeout") {
                                had_error = true;
                                debug!(
                                    "Register '{}': {} - triggering reconnection",
                                    reg_def.name, e
                                );
                            } else {
                                debug!("Register '{}': {}", reg_def.name, e);
                            }
                            values.push("ERROR".to_string());
                            console_entries.push(format!("{} = ERROR", reg_def.name));

                            // Break early on connection error
                            if had_error {
                                break;
                            }
                        }
                    }
                }

                drop(ctx_guard);

                // If we had a connection error, signal reconnection and mark as disconnected
                if had_error {
                    let _ = reconnect_tx.send(()).await;
                    was_disconnected = true;
                    continue;
                }

                // CSV format
                let csv_line = format!("{},{}\n", timestamp, values.join(","));

                // Console format (more readable)
                let console_line = format!("[{}] {}", timestamp, console_entries.join(", "));

                // Print to console
                debug!("{}", console_line);

                // Write CSV to log file
                if let Err(e) = append_to_log(&config.log_file, &csv_line) {
                    error!("Error writing to log file: {}", e);
                }
            }
        }
    }
}

fn append_to_log(log_file: &str, content: &str) -> Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_file)
        .with_context(|| format!("Failed to open log file: {}", log_file))?;

    file.write_all(content.as_bytes())
        .context("Failed to write to log file")?;

    Ok(())
}
