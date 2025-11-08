# Build Instructions

## Current Issue

The backend build is failing because the Windows SDK is not installed. The linker can't find `kernel32.lib`.

## Solution Options

### Option 1: Install Windows SDK (Recommended)

1. Open **Visual Studio Installer**
2. Click **"Modify"** on Visual Studio 2022 Community
3. Go to **"Individual components"** tab
4. Search for **"Windows SDK"**
5. Check the latest **Windows 10/11 SDK** (e.g., "Windows 10 SDK (10.0.22621.0)")
6. Click **"Modify"** to install
7. After installation, **restart your terminal**
8. Try building again:
   ```powershell
   cd backend
   cargo build
   ```

### Option 2: Install MinGW-w64 for GNU Toolchain

If you prefer using the GNU toolchain:

1. Download MinGW-w64 from: https://www.mingw-w64.org/downloads/
   - Or use chocolatey: `choco install mingw`
2. Add MinGW bin directory to PATH
3. Set GNU toolchain as default:
   ```powershell
   rustup default stable-x86_64-pc-windows-gnu
   ```
4. Build:
   ```powershell
   cd backend
   cargo build
   ```

## After Build Succeeds

Once the build works, you can run:

**Terminal 1 - Backend:**
```powershell
cd backend
cargo run
```

**Terminal 2 - Frontend:**
```powershell
cd frontend
npm run dev
```

Then open http://localhost:3001 in your browser!

