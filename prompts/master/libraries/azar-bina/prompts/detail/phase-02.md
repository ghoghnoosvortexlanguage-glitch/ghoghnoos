# UV فاز 2: موتور تصویر (کلاسیک)

## گام 2.1 بافر تصویر و فرمت پیکسل
تحویلی: image buffer با stride/alignment، فرمت‌های u8/u16/f16/f32، planar/interleaved، YUV/NV12، view/ROI بدون کپی، تبدیل SIMD.
آزمون: تبدیل رفت‌وبرگشت؛ امنیت: ROI بیرون مرز رد.

## گام 2.2 تبدیل هندسی
تحویلی: resize (nearest/bilinear/bicubic/Lanczos/area با prefilter)، affine/perspective warp، remap، چرخش، crop/pad، undistort.
آزمون: درستی نمونه‌برداری (مرکز پیکسل، نیم‌پیکسل) با تصاویر مرجع ریاضی؛ مقایسه عددی با مرجع (تلرانس).
سرعت: ≥ مرجع روی همان ماشین (SIMD + چندنخی)؛ نسخه‌ی GPU.

## گام 2.3 فیلترها و مورفولوژی
تحویلی: conv جدایی‌پذیر، gaussian، box (O(1))، median (O(1)-مفهومی)، bilateral، guided، sobel/scharr، laplacian، erode/dilate/open/close، distance transform، connected components.
آزمون: تفاضلی با تعریف مستقیم؛ سرعت.

## گام 2.4 رنگ و آمار
تحویلی: فضاهای رنگ (RGB/HSV/Lab/YCbCr)، histogram، equalization، CLAHE، white balance، gamma/tone mapping، تبدیل جعبه‌ای/انتگرال.

## گام 2.5 ویژگی‌ها و جریان نوری کلاسیک
تحویلی: edge (Canny-مفهومی با hysteresis)، گوشه (Harris/Shi-Tomasi/FAST-مفهومی)، descriptor دودویی مقاوم (طراحی خودمان از روی مفهوم)، هرم تصویر، Lucas-Kanade هرمی، Farneback-مفهومی.
آزمون: ثبات ویژگی تحت چرخش/مقیاس/نور؛ benchmark تکرارپذیری.

## گام 2.6 هندسه‌ی چندنما
تحویلی: homography/essential/fundamental با RANSAC پایدار (MAGSAC-مفهومی)، کالیبراسیون دوربین (Zhang-مفهومی)، triangulation، PnP، bundle adjustment سبک.
آزمون: داده‌ی مصنوعی با حقیقت زمین (گام 1.5)؛ خطای بازتاب.

## گام 2.7 نسخه‌ی GPU
تحویلی: همه‌ی عملیات پرتکرار روی compute آذر با انتخاب خودکار CPU/GPU؛ تست برابری.

## گام 2.8 پذیرش فاز 2
- همه‌ی عملیات: درستی در برابر مرجع در تلرانس، سرعت ≥ مرجع؛ گزارش benchmarks/results/image.md.
