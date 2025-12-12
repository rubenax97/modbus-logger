# Modbus Logger

A high-performance, production-ready Modbus TCP/RTU data logger with automatic reconnection and comprehensive error handling.

## Features

- ✅ **Dual Protocol Support**: Modbus TCP and Modbus RTU (Serial)
- ✅ **Multiple Function Codes**: Holding Registers, Input Registers, Coils, Discrete Inputs
- ✅ **Multiple Data Types**: U16, I16, U32, I32, F32 (IEEE 754)
- ✅ **Automatic Reconnection**: Exponential backoff with configurable retry logic
- ✅ **Connection Monitoring**: Real-time connection state tracking
- ✅ **Flexible Configuration**: INI-based configuration with command-line override
- ✅ **CSV Logging**: Timestamped data with individual columns per register
- ✅ **Structured Logging**: Configurable log levels (DEBUG, INFO, WARN, ERROR)
- ✅ **Timeouts & Error Handling**: Connection and read timeouts with proper error classification
- ✅ **Serial Port Configuration**: Full control over parity, data bits, stop bits, flow control
- ✅ **Windows Metadata**: Professional executable with embedded version info and icon support

## Quick Start

### Installation

```bash
# Clone the repository
git clone https://github.com/rubenax97/modbus-logger.git
cd modbus-logger

# Build the project
cargo build --release
```

### Basic Usage

```bash
# Run with default config.ini
cargo run --release

# Or specify a custom config file
cargo run --release -- --config myconfig.ini
.\target\release\modbus-logger.exe --config production.ini
```

### Configuration

Create a `config.ini` file:

#### TCP Example

```ini
[modbus]
# Connection type: tcp or serial
connection_type = tcp

# TCP connection parameters
server = 192.168.1.100
port = 502

# Common parameters
slave_id = 1
log_file = modbus_data.csv
frequency_ms = 1000

# Register definitions
[register.Temperature]
address = 0
type = f32
function = holding

[register.Pressure]
address = 2
type = f32
function = holding

[register.Status]
address = 100
type = u16
function = holding
```

#### Serial (RTU) Example

```ini
[modbus]
connection_type = serial

# Serial connection parameters
serial_port = COM3          # or /dev/ttyUSB0 on Linux
baud_rate = 9600
parity = none               # Options: none, even, odd
data_bits = 8               # Options: 5, 6, 7, 8
stop_bits = 1               # Options: 1, 2
flow_control = none         # Options: none, software, hardware

# Common parameters
slave_id = 1
log_file = modbus_data.csv
frequency_ms = 1000

# Registers...
[register.Temperature]
address = 0
type = f32
function = holding
```

## Supported Register Types

| Type | Description | Registers | Range |
|------|-------------|-----------|-------|
| `u16` | Unsigned 16-bit | 1 | 0 to 65,535 |
| `i16` | Signed 16-bit | 1 | -32,768 to 32,767 |
| `u32` | Unsigned 32-bit | 2 | 0 to 4,294,967,295 |
| `i32` | Signed 32-bit | 2 | -2,147,483,648 to 2,147,483,647 |
| `f32` | IEEE 754 Float | 2 | ±3.4×10³⁸ |

## Supported Function Codes

- `holding` or `3` - Read Holding Registers (default)
- `input` or `4` - Read Input Registers  
- `coils` or `1` - Read Coils
- `discrete_inputs` or `2` - Read Discrete Inputs

## Register Address Formats

```ini
# Decimal
address = 100

# Hexadecimal
address = 0x64
address = 0x1A2F
```

## Logging

Control log verbosity with the `RUST_LOG` environment variable:

```bash
# Windows PowerShell
$env:RUST_LOG="debug"; cargo run    # Show all logs including data readings
$env:RUST_LOG="info"; cargo run     # Show connection status (default)
$env:RUST_LOG="warn"; cargo run     # Show warnings and errors only
$env:RUST_LOG="error"; cargo run    # Show errors only

# Linux/Mac
RUST_LOG=debug cargo run
RUST_LOG=info cargo run
```

## Output Format

### Console Output (INFO level)
```
[2025-12-12 10:30:00] INFO Loaded configuration from: config.ini
[2025-12-12 10:30:00] INFO   Connection: TCP
[2025-12-12 10:30:00] INFO   Server: 192.168.1.100:502
[2025-12-12 10:30:00] INFO Connecting to 192.168.1.100:502...
[2025-12-12 10:30:01] INFO ✓ Connected! Reading 3 defined registers
```

### Console Output (DEBUG level)
```
[2025-12-12 10:30:02.123] Temperature = 25.50, Pressure = 1013.25, Status = 1
[2025-12-12 10:30:03.125] Temperature = 25.51, Pressure = 1013.26, Status = 1
```

### CSV File Output
```csv
Timestamp,Temperature,Pressure,Status
2025-12-12 10:30:02.123,25.50,1013.25,1
2025-12-12 10:30:03.125,25.51,1013.26,1
2025-12-12 10:30:04.127,25.52,1013.27,1
```

## Connection Reliability

- **Automatic Reconnection**: Exponential backoff (1s → 2s → 4s → 8s → 16s → 32s → 60s max)
- **Connection Timeout**: 10 seconds for initial connection
- **Read Timeout**: 5 seconds per register read operation
- **Error Classification**: Distinguishes between connection errors (reconnect) and protocol errors (log only)
- **State Tracking**: Logs `CONNECTION_ERROR` and `CONNECTION_RESTORED` events

## Command Line Options

```bash
modbus-logger [OPTIONS]

Options:
  -c, --config <CONFIG>  Path to the configuration file [default: config.ini]
  -h, --help            Print help
  -V, --version         Print version
```

## Building for Production

```bash
# Build optimized release binary
cargo build --release

# Binary location
# Windows: target\release\modbus-logger.exe
# Linux:   target/release/modbus-logger
```

### Windows: Adding an Icon

1. Create an `assets` directory
2. Place your icon as `assets/icon.ico`
3. Uncomment the icon line in `build.rs`
4. Rebuild

The executable will have embedded metadata visible in Windows Explorer properties.

## Examples

See the `config-tcp.example.ini` and `config-serial.example.ini` files for complete configuration examples.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

**Copyright (c) 2025 Ruben Artero**

When using or modifying this code, you must retain the copyright notice and license text.

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for details on the code of conduct and the process for submitting pull requests.

## Author

**Ruben Artero** - [rubenax97@gmail.com](mailto:rubenax97@gmail.com)

## Acknowledgments

- Built with [tokio-modbus](https://crates.io/crates/tokio-modbus)
- Powered by [Tokio](https://tokio.rs/) async runtime

