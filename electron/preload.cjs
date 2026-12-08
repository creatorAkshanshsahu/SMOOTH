const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('smoothWindow', Object.freeze({
  minimize: () => ipcRenderer.invoke('smooth:window:minimize'),
  toggleMaximize: () => ipcRenderer.invoke('smooth:window:toggle-maximize'),
  close: () => ipcRenderer.invoke('smooth:window:close'),
}));
