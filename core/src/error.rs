#[derive(Debug, PartialEq)]
pub enum FlashError {
    /// زمانی که داده‌های دریافتی از شبکه هنوز کامل نیستند
    Incomplete,
    /// زمانی که کلاینت فرمت اشتباهی فرستاده است
    InvalidProtocol(String),
    /// خطاهای مربوط به سیستم و ورودی/خروجی
    IoError(String),
}

/// یک تایپ Result سفارشی برای راحتی کار در کل پروژه
pub type Result<T> = std::result::Result<T, FlashError>;