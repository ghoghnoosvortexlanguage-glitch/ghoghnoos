# UV فاز 6: تشخیص اشیا و سگمنتیشن

## گام 6.1 خانواده‌ی backbone
تحویلی: چند اندازه (nano تا large) conv-محور و ترکیبی conv+attention، طراحی با بودجه‌ی latency (hardware-aware)، آموزش خودنظارتی روی داده‌ی مجاز.
آزمون: ImageNet-مشابه با داده‌ی مجاز؛ نمودار دقت-تأخیر در برابر مراجع.

## گام 6.2 detector
تحویلی: head anchor-free، assigner پویا، loss کیفیت-محور، چندمقیاسه، پشتیبانی چرخیده (oriented) اختیاری.
آزمون: mAP روی بخش‌های small/medium/large؛ مقایسه با baseline.

## گام 6.3 post-processing سریع
تحویلی: NMS SIMD/GPU (و روش‌های بدون NMS)، soft-NMS، class-agnostic.
سرعت: میکروثانیه‌ی NMS برای ۱۰۰۰۰ باکس.

## گام 6.4 instance segmentation
تحویلی: head ماسک (prototype-based مفهومی)، ماسک با رزولوشن بالا، refinement لبه.
آزمون: mask-mAP، boundary-IoU.

## گام 6.5 semantic/panoptic
تحویلی: head چندمقیاسه سبک، PQ.

## گام 6.6 segmentation تعاملی (prompt-based)
تحویلی: ماسک از نقطه/باکس، refinement کلیک، encoder یک‌بار + decoder سبک real-time.
آزمون: IoU بر حسب تعداد کلیک.

## گام 6.7 استحکام
تحویلی: تست شیء کوچک، پوشش، نور، انحراف دامنه (domain shift)، تقویت تعمیم.

## گام 6.8 پذیرش فاز 6
- نمودار Pareto دقت-تأخیر در برابر مراجع روی همان سخت‌افزار؛ گزارش صادقانه.
