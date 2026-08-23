use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Permission {
    Read,
    Write,
    Admin,
}

#[derive(Debug, Clone)]
pub struct User {
    pub username: String,
    /// نگاشتِ پیشوندِ کلید (Prefix) به سطح دسترسی
    /// مثال: "session:" -> Permission::Write
    pub allowed_prefixes: HashMap<String, Permission>,
    pub is_admin: bool,
}

impl User {
    pub fn new(username: String, is_admin: bool) -> Self {
        Self {
            username,
            allowed_prefixes: HashMap::new(),
            is_admin,
        }
    }

    pub fn grant(&mut self, prefix: String, perm: Permission) {
        self.allowed_prefixes.insert(prefix, perm);
    }

    /// این تابع قلب امنیتی ماست: چک می‌کنه کاربر می‌تونه به این کلید دسترسی داشته باشه؟
    pub fn can_access(&self, key: &str, required_perm: Permission) -> bool {
        // ادمین به همه چیز دسترسی داره
        if self.is_admin {
            return true;
        }

        // می‌گردیم ببینیم آیا کلید با پیشوندهای مجاز این کاربر شروع میشه؟
        for (prefix, perm) in &self.allowed_prefixes {
            if key.starts_with(prefix) {
                // اگه دسترسی Read می‌خواد، Write هم داشته باشه اوکیه
                if required_perm == Permission::Read && (*perm == Permission::Read || *perm == Permission::Write) {
                    return true;
                }
                // اگه دسترسی Write می‌خواد، حتماً باید Write داشته باشه
                if required_perm == Permission::Write && *perm == Permission::Write {
                    return true;
                }
            }
        }
        false
    }
}

pub struct AclManager {
    users: HashMap<String, User>,
}

impl AclManager {
    pub fn new() -> Self {
        let mut manager = Self {
            users: HashMap::new(),
        };
        // وقتی دیتابیس بالا میاد، یه یوزر root پیش‌فرض می‌سازیم
        manager.add_user(User::new("root".to_string(), true));
        manager
    }

    pub fn add_user(&mut self, user: User) {
        self.users.insert(user.username.clone(), user);
    }

    pub fn get_user(&self, username: &str) -> Option<&User> {
        self.users.get(username)
    }
}