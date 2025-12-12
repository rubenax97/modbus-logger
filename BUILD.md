# Windows Build Resources

This project includes a `build.rs` script that adds Windows metadata to the compiled executable.

## Metadata Added

The build script automatically embeds the following information into the .exe file:
- **Product Name**: Modbus Logger
- **File Description**: Modbus TCP/RTU Data Logger
- **Company Name**: Your Company (customize in build.rs)
- **Copyright**: Copyright © 2025 (customize in build.rs)
- **Version**: Taken from Cargo.toml

## Adding an Application Icon

To add a custom icon to your executable:

1. Create an `assets` directory in the project root
2. Place your icon file as `assets/icon.ico` (must be .ico format)
3. Uncomment the icon line in `build.rs`:
   ```rust
   res.set_icon("assets/icon.ico");
   ```

### Creating an .ico file

You can create an .ico file from a PNG using online tools or:
- **ImageMagick**: `convert icon.png -define icon:auto-resize=256,128,64,48,32,16 icon.ico`
- **GIMP**: Export as .ico and select multiple sizes
- Online converters: convertio.co, favicon.io, etc.

Recommended sizes: 16x16, 32x32, 48x48, 64x64, 128x128, 256x256

## Customizing Metadata

Edit `build.rs` to customize the metadata:

```rust
res.set("CompanyName", "Your Company Name")
   .set("LegalCopyright", "Copyright © 2025 Your Company")
   .set("ProductName", "Your Product Name");
```

## Viewing the Metadata

After building, you can view the embedded metadata:
- Right-click the .exe → Properties → Details tab
- The icon will appear in Windows Explorer and on the taskbar

## Build Requirements

The `winres` crate is only required on Windows and is automatically handled by the build dependencies in Cargo.toml.
