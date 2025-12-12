use anyhow::{Context, Result};
use clap::Parser;
use log::{error, info};
use std::{env, path::PathBuf};
use tokio;

mod modbus;
mod types;

use modbus::{connection_monitor_task, data_logger_task};
use types::{ConnectionConfig, ConnectionState, ModbusConfig};

#[derive(Parser, Debug)]
#[command(name = "modbus-logger")]
#[command(author = env!("CARGO_PKG_AUTHORS"), version = env!("CARGO_PKG_VERSION"), about = "Modbus TCP/RTU data logger", long_about = None)]
struct Args {
    /// Path to the configuration file
    #[arg(short, long, default_value = "config.ini")]
    config: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logger
    env_logger::init();

    let args = Args::parse();

    let config = ModbusConfig::from_ini(&args.config).context(format!(
        "Failed to load configuration from '{}'",
        args.config.display()
    ))?;
    info!("Loaded configuration from: {}", args.config.display());

    match &config.connection {
        ConnectionConfig::Tcp(tcp_config) => {
            println!("{:?}", tcp_config);
        }
        ConnectionConfig::Serial(serial_config) => {
            println!("{:?}", serial_config);
        }
    }

    println!("  Slave ID: {}", config.slave_id);
    println!("  Log File: {}", config.log_file);
    println!("  Frequency: {} ms", config.frequency_ms);
    println!("  Registers:");
    for reg in &config.registers {
        println!(
            "    - {} @ {:#x} ({:?}, {:?})",
            reg.name, reg.address, reg.reg_type, reg.function_code
        );
    }

    // Create a watch channel for connection state
    let (state_tx, state_rx) = tokio::sync::watch::channel(ConnectionState::Disconnected);
    // Create a channel for reconnection signals
    let (reconnect_tx, reconnect_rx) = tokio::sync::mpsc::channel(1);

    // Spawn connection monitor task
    let config_clone = config.clone();
    let monitor_handle = tokio::spawn(async move {
        connection_monitor_task(config_clone, state_tx, reconnect_rx).await;
    });

    // Spawn data logger task
    let logger_handle = tokio::spawn(async move {
        if let Err(e) = data_logger_task(config, state_rx, reconnect_tx).await {
            error!("Logger task error: {}", e);
        }
    });

    // Wait for both tasks (they run indefinitely)
    let _ = tokio::try_join!(monitor_handle, logger_handle);

    Ok(())
}
