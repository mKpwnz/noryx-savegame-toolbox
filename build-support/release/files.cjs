const LEGACY = Object.freeze({windows: 'noryx-uptime-tools.exe', linux: 'noryx-uptime-tools-linux-x64.AppImage'});
function filesFor(version) {
    if (!/^\d+\.\d+\.\d+$/.test(version) || version.length > 32) throw new Error('Invalid asset version.');
    const prefix = `noryx-uptime-tools-v${version}`;
    return {windows: `${prefix}-windows-x64.exe`, linux: `${prefix}-linux-x64.AppImage`,
        macos_arm64: `${prefix}-macos-arm64.dmg`, macos_x64: `${prefix}-macos-x64.dmg`};
}
function noticesFor(version) {
    const files = filesFor(version);
    return Object.fromEntries(Object.entries(files).map(([platform, file]) =>
        [platform, file.replace(/\.(exe|AppImage|dmg)$/, '-notices.txt')]));
}
function licensesFile(version) {
    filesFor(version);
    return `noryx-uptime-tools-v${version}-licenses.txt`;
}
module.exports = {LEGACY, filesFor, noticesFor, licensesFile};
