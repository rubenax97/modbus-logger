# Assets Directory

Place your application icon here as `icon.ico` to include it in the Windows build.

The icon should be in .ico format with multiple sizes (16x16, 32x32, 48x48, 64x64, 128x128, 256x256).

After adding the icon, uncomment the following line in `build.rs`:
```rust
res.set_icon("assets/icon.ico");
```
