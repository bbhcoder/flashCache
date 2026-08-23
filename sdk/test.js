const { FlashClient } = require('./index.linux-x64-gnu.node');

async function run() {
    // یادت باشه سرور دیتابیست تو یه ترمینال دیگه ران باشه (cargo run -p server)
    const client = new FlashClient();
    
    console.log("⏳ Connecting to Flash Cache...");
    await client.connect("127.0.0.1:6379");
    console.log("✅ Connected!\n");

    // لاگین با ادمین
    const auth = await client.execute(["AUTH", "root"]);
    console.log("🔐 AUTH root ->", auth);

    // سوییچ به یک پروژه
    const proj = await client.execute(["PROJECT", "js_project"]);
    console.log("📁 PROJECT js_project ->", proj);

    // ست کردن دیتا
    const setRes = await client.execute(["SET", "my_key", "Hello from Node.js (N-API)!"]);
    console.log("📝 SET my_key ->", setRes);

    // گرفتن دیتا
    const getRes = await client.execute(["GET", "my_key"]);
    console.log("📖 GET my_key ->", getRes);
}

run().catch(console.error);