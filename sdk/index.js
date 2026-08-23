const os = require('os');
const platform = os.platform();
const arch = os.arch();

let nativeBinding = null;

try {
    if (platform === 'linux' && arch === 'x64') {
        try {
            // اول تلاش برای لینوکس استاندارد (GNU)
            nativeBinding = require('./index.linux-x64-gnu.node');
        } catch (e) {
            // فال‌بک برای کانتینرهای Alpine (MUSL)
            nativeBinding = require('./index.linux-x64-musl.node');
        }
    } else if (platform === 'win32' && arch === 'x64') {
        // ویندوز
        nativeBinding = require('./index.win32-x64-msvc.node');
    } else if (platform === 'darwin') {
        // مک (در صورت نیاز به کامپایل در آینده)
        nativeBinding = require(`./flash-client.darwin-${arch}.node`);
    } else {
        throw new Error(`Unsupported OS/Architecture: ${platform} ${arch}`);
    }
} catch (e) {
    console.error("❌ Failed to load Flash Cache native bindings.", e);
    throw e;
}

module.exports = nativeBinding;