const path = require('node:path');
const { app, BrowserWindow, Menu, ipcMain } = require('electron');

let mainWindow;

function getFocusedWindow() {
  return BrowserWindow.getFocusedWindow() || mainWindow;
}

function registerWindowControls() {
  ipcMain.handle('smooth:window:minimize', () => {
    getFocusedWindow()?.minimize();
  });
  ipcMain.handle('smooth:window:toggle-maximize', () => {
    const window = getFocusedWindow();
    if (!window) return false;
    if (window.isMaximized()) window.unmaximize();
    else window.maximize();
    return window.isMaximized();
  });
  ipcMain.handle('smooth:window:close', () => {
    getFocusedWindow()?.close();
  });
}

function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1440,
    height: 920,
    minWidth: 880,
    minHeight: 620,
    show: false,
    frame: false,
    titleBarStyle: 'hidden',
    backgroundColor: '#0b0d10',
    autoHideMenuBar: true,
    webPreferences: {
      preload: path.join(__dirname, 'preload.cjs'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
    },
  });

  mainWindow.removeMenu();
  mainWindow.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
  mainWindow.webContents.on('will-navigate', (event, url) => {
    // The app is bundled locally. Do not let renderer content navigate to remote pages.
    if (!url.startsWith('file://')) event.preventDefault();
  });
  mainWindow.once('ready-to-show', () => mainWindow.show());
  mainWindow.on('closed', () => { mainWindow = null; });
  mainWindow.loadFile(path.join(__dirname, '..', 'index.html'));
}

app.whenReady().then(() => {
  app.setName('SMOOTH');
  Menu.setApplicationMenu(null);
  registerWindowControls();
  createWindow();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
