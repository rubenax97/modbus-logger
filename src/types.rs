use anyhow::{Context, Result};
use std::path::Path;

#[derive(Debug, Clone)]
pub enum RegisterType {
    U16,
    I16,
    U32,
    I32,
    F32,
}

impl RegisterType {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "u16" => Ok(RegisterType::U16),
            "i16" => Ok(RegisterType::I16),
            "u32" => Ok(RegisterType::U32),
            "i32" => Ok(RegisterType::I32),
            "f32" | "float" => Ok(RegisterType::F32),
            _ => Err(anyhow::anyhow!("Unknown register type: {}", s)),
        }
    }

    pub fn register_count(&self) -> u16 {
        match self {
            RegisterType::U16 | RegisterType::I16 => 1,
            RegisterType::U32 | RegisterType::I32 | RegisterType::F32 => 2,
        }
    }

    pub fn parse_value(&self, registers: &[u16]) -> String {
        match self {
            RegisterType::U16 => registers[0].to_string(),
            RegisterType::I16 => (registers[0] as i16).to_string(),
            RegisterType::U32 => {
                let value = ((registers[0] as u32) << 16) | (registers[1] as u32);
                value.to_string()
            }
            RegisterType::I32 => {
                let value = ((registers[0] as u32) << 16) | (registers[1] as u32);
                (value as i32).to_string()
            }
            RegisterType::F32 => {
                let value = ((registers[0] as u32) << 16) | (registers[1] as u32);
                format!("{:.2}", f32::from_bits(value))
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum FunctionCode {
    ReadCoils,
    ReadDiscreteInputs,
    ReadHoldingRegisters,
    ReadInputRegisters,
}

impl FunctionCode {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "1" | "read_coils" | "coils" => Ok(FunctionCode::ReadCoils),
            "2" | "read_discrete_inputs" | "discrete_inputs" => Ok(FunctionCode::ReadDiscreteInputs),
            "3" | "read_holding_registers" | "holding" => Ok(FunctionCode::ReadHoldingRegisters),
            "4" | "read_input_registers" | "input" => Ok(FunctionCode::ReadInputRegisters),
            _ => Err(anyhow::anyhow!("Unknown function code: {}", s)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RegisterDef {
    pub name: String,
    pub address: u16,
    pub reg_type: RegisterType,
    pub function_code: FunctionCode,
}

#[derive(Debug, Clone)]
pub struct ModbusSerialConfig {
    pub port: String,
    pub baud_rate: u32,
    pub parity: String,
    pub stop_bits: u8,
    pub data_bits: u8,
    pub flow_control: String,
}

#[derive(Debug, Clone)]
pub struct ModbusTcpConfig {
    pub server: String,
    pub port: u16,
}

#[derive(Debug, Clone)]
pub enum ConnectionConfig {
    Tcp(ModbusTcpConfig),
    Serial(ModbusSerialConfig),
}

#[derive(Debug, Clone)]
pub struct ModbusConfig {
    pub connection: ConnectionConfig,
    pub slave_id: u8,
    pub log_file: String,
    pub frequency_ms: u64,
    pub registers: Vec<RegisterDef>,
}

impl ModbusConfig {
    pub fn from_ini(path: &Path) -> Result<Self> {
        let mut conf = configparser::ini::Ini::new();
        conf.load(path)
            .map_err(|e| anyhow::anyhow!("Failed to load config file {}: {}", path.display(), e))?;

        // Determine connection type and create appropriate config
        let connection_type_str = conf
            .get("modbus", "connection_type")
            .unwrap_or_else(|| "tcp".to_string());
        
        let connection = match connection_type_str.to_lowercase().as_str() {
            "tcp" => {
                let server = conf.get("modbus", "server")
                    .context("Missing 'server' for TCP connection")?;
                let port = conf.get("modbus", "port")
                    .context("Missing 'port' for TCP connection")?
                    .parse::<u16>()
                    .context("Invalid 'port' value")?;
                
                ConnectionConfig::Tcp(ModbusTcpConfig {
                    server,
                    port,
                })
            }
            "serial" | "rtu" => {
                let port = conf.get("modbus", "serial_port")
                    .context("Missing 'serial_port' for Serial connection")?;
                let baud_rate = conf.get("modbus", "baud_rate")
                    .context("Missing 'baud_rate' for Serial connection")?
                    .parse::<u32>()
                    .context("Invalid 'baud_rate' value")?;
                let parity = conf.get("modbus", "parity")
                    .unwrap_or_else(|| "none".to_string());
                let stop_bits = conf.get("modbus", "stop_bits")
                    .unwrap_or_else(|| "1".to_string())
                    .parse::<u8>()
                    .context("Invalid 'stop_bits' value")?;
                let data_bits = conf.get("modbus", "data_bits")
                    .unwrap_or_else(|| "8".to_string())
                    .parse::<u8>()
                    .context("Invalid 'data_bits' value")?;
                let flow_control = conf.get("modbus", "flow_control")
                    .unwrap_or_else(|| "none".to_string());
                
                ConnectionConfig::Serial(ModbusSerialConfig {
                    port,
                    baud_rate,
                    parity,
                    stop_bits,
                    data_bits,
                    flow_control,
                })
            }
            _ => return Err(anyhow::anyhow!("Invalid connection_type. Must be 'tcp' or 'serial'")),
        };

        let slave_id = conf
            .get("modbus", "slave_id")
            .context("Missing 'slave_id' in config")?
            .parse::<u8>()
            .context("Invalid slave_id")?;

        let log_file = conf
            .get("modbus", "log_file")
            .unwrap_or_else(|| "modbus_data.log".to_string());

        let frequency_ms = conf
            .get("modbus", "frequency_ms")
            .unwrap_or_else(|| "1000".to_string())
            .parse::<u64>()
            .context("Invalid frequency_ms")?;

        // Parse register definitions
        let mut registers = Vec::new();
        
        let sections = conf.sections();
        for section_name in sections {
            if section_name.starts_with("register.") {
                let reg_name = section_name.strip_prefix("register.").unwrap().to_string();
                
                let address = conf
                    .get(&section_name, "address")
                    .and_then(|s| {
                        // Support both decimal and hexadecimal (0x prefix)
                        if s.trim().starts_with("0x") || s.trim().starts_with("0X") {
                            u16::from_str_radix(s.trim().trim_start_matches("0x").trim_start_matches("0X"), 16).ok()
                        } else {
                            s.parse::<u16>().ok()
                        }
                    })
                    .context(format!("Missing or invalid 'address' in [{}]", section_name))?;
                
                let type_str = conf
                    .get(&section_name, "type")
                    .context(format!("Missing 'type' in [{}]", section_name))?;
                let reg_type = RegisterType::from_str(&type_str)
                    .context(format!("Invalid type in [{}]", section_name))?;
                
                let func_str = conf
                    .get(&section_name, "function")
                    .unwrap_or_else(|| "holding".to_string());
                let function_code = FunctionCode::from_str(&func_str)
                    .context(format!("Invalid function in [{}]", section_name))?;
                
                registers.push(RegisterDef {
                    name: reg_name,
                    address,
                    reg_type,
                    function_code,
                });
            }
        }

        if registers.is_empty() {
            return Err(anyhow::anyhow!("No registers defined in config file"));
        }

        Ok(ModbusConfig {
            connection,
            slave_id,
            log_file,
            frequency_ms,
            registers,
        })
    }
}

#[derive(Debug, Clone)]
pub enum ConnectionState {
    Disconnected,
    Connected(std::sync::Arc<tokio::sync::Mutex<tokio_modbus::client::Context>>),
}
