# Obsidian Config Sync

A lightweight personal utility for Windows that syncs Obsidian configurations across multiple vaults via NTFS junction points. Any config change in one vault automatically applies to all linked vaults.

**English** | [简体中文](README.zh-CN.md)

## Features
- Single executable, zero dependencies, no installation required
- Remembers your main config path automatically after first setup
- Automatically backs up original vault configs, fully reversible
- Interactive CLI, zero learning curve
- Only syncs the `.obsidian` config directory — your notes stay completely separate and untouched

## Requirements
- Windows 10 / Windows 11
- NTFS file system only
- Administrator privileges (tool will request automatically on launch)

## Usage

### Before you start
**Fully close Obsidian** before running the tool to avoid file lock errors.

### First time setup
1. Download `obsidian_sync.exe` from Releases
2. Double-click to run and accept the administrator prompt
3. Enter the full path to your main vault's `.obsidian` folder, for example:
   ```
   C:\Users\KING\Documents\Obsidian Vault\.obsidian
   ```
   Press Enter. The path will be saved locally for future use.
4. Enter the root path of each vault you want to sync, for example:
   ```
   D:\3Dgaussian\cuda_learning
   ```
   Press Enter to create the junction.
5. When finished, enter `q` to exit.
6. Open Obsidian and switch vaults — all configurations are now synced.

### Add a new vault
1. Close Obsidian
2. Run the tool, confirm your main config path and press Enter to keep it
3. Enter the new vault's root path and press Enter
4. Enter `q` to exit

### Fix after moving folders
Junctions break if you move the main config or vault folders. To fix:
1. Close Obsidian
2. Run the tool
   - If main config moved: enter `n` when prompted, then type the new path
   - If only a vault moved: enter the new vault path directly; the tool will replace the old junction automatically
3. Exit when done

### Disable sync (restore independent config)
1. Close Obsidian
2. Open the vault's root folder
3. Delete the `.obsidian` junction folder (marked with a shortcut arrow icon)
4. Rename `.obsidian_backup` back to `.obsidian` to restore the vault's original config

## FAQ
- **Junction creation failed?**
  Make sure Obsidian is fully closed, the path is correct, and the tool is running with administrator privileges.

- **Configs aren't syncing?**
  Restart Obsidian for changes to take effect. Verify the `.obsidian` folder in the target vault has a shortcut arrow icon.

- **Will I lose my notes?**
  No. The tool only operates on the `.obsidian` config directory and never modifies your notes or attachments.

## License
MIT License
