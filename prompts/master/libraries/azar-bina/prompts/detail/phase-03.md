# UV فاز 3: موتور مدل و آموزش

## گام 3.1 IR مدل
تحویلی: گراف محاسباتی مدل (عملگرها، shape inference، dtype)، تبدیل از/به کد غغنوس، بررسی اعتبار، چاپ/تجسم.

## گام 3.2 مجموعه‌ی عملگرها
تحویلی: conv (dw/grouped/dilated/transposed)، norm (BN/GN/LN)، attention (window/deformable-مفهومی)، pooling، upsample، roi-align، nms، deform-conv-مفهومی، فعال‌سازها؛ هرکدام forward/backward روی CPU و GPU از آذر.
آزمون: gradcheck ۱۰۰٪؛ تفاضلی CPU/GPU.

## گام 3.3 فرمت مدل
تحویلی: استفاده از فرمت امن آذر (13.7) + متادیتای بینایی (preprocess، برچسب‌ها، نسخه، مجوز داده‌ی آموزشی)، امضا.

## گام 3.4 حلقه‌ی آموزش
تحویلی: trainer با DataLoader فاز 1، mixed precision، grad accumulation، EMA، checkpoint/resume دقیق (بازتولید بیت‌به‌بیت در حالت قطعی)، logging، early stopping، multi-GPU در صورت وجود.
آزمون: آموزش دوباره با seed یکسان = نتیجه‌ی یکسان؛ resume = ادامه‌ی دقیق.

## گام 3.5 augmentation اختصاصی
تحویلی: هندسی/رنگی/نور/تاری حرکت/فشرده‌سازی JPEG/نویز/occlusion/mosaic/mixup/copy-paste، روی GPU، با پشتیبانی برچسب‌ها (باکس، ماسک، کلیدنقطه).
آزمون: برچسب‌ها بعد از augment معتبر (تست هندسی).

## گام 3.6 جست‌وجوی معماری و hyperparameter
تحویلی: ابزار sweep با بودجه، جست‌وجوی معماری سبک (scaling قاعده‌مند عرض/عمق/وضوح)، ثبت آزمایش، ablation خودکار.

## گام 3.7 distillation و quantization-aware training
تحویلی: distillation (logit/feature)، QAT int8، نمایش افت دقت.

## گام 3.8 پذیرش فاز 3
- آموزش یک classifier کوچک و یک detector کوچک روی داده‌ی مصنوعی تا معیار مشخص؛ بازتولیدپذیری؛ گزارش.
