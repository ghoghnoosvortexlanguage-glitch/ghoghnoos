# UV فاز 13: بینایی کلاسیک تکمیلی (برابری با OpenCV)

## گام 13.1 کانتور و تحلیل شکل
تحویلی: findContours (سلسله‌مراتب)، approxPolyDP، convex hull، convexity defects، moments، minAreaRect/minEnclosingCircle/fitEllipse، matchShapes، point-in-polygon، فاصله‌ی خط/نقطه، momentهای Hu.
آزمون: درستی هندسی با مثال‌های ریاضی و تفاضلی با مرجع (ابزار تست)؛ سرعت SIMD.

## گام 13.2 Hough و تطبیق الگو
تحویلی: Hough خط (استاندارد/احتمالاتی)، دایره، generalized Hough، template matching (همه‌ی روش‌های نرمال‌شده، FFT-محور)، تشخیص خط/دایره‌ی پایدار.
آزمون: داده‌ی مصنوعی با حقیقت زمین.

## گام 13.3 سگمنتیشن کلاسیک
تحویلی: watershed (marker-based)، GrabCut-مفهومی، SLIC و superpixelهای دیگر، mean-shift، k-means رنگ/ویژگی، region growing، Otsu و آستانه‌گذاری تطبیقی، چندسطحی.
آزمون: IoU روی داده‌ی مصنوعی/مجاز؛ سرعت.

## گام 13.4 پس‌زمینه و حرکت
تحویلی: background subtraction (مدل گاوسی مخلوط و KNN-مفهومی)، تشخیص حرکت، فریم‌تفاضل، سایه‌زدایی.
آزمون: داده‌ی ویدئویی مصنوعی/مجاز؛ F-measure.

## گام 13.5 بازسازی و بهبود تصویر
تحویلی: inpainting (Telea/FMM و PDE-محور)، denoise (NLM، BM3D-مفهومی)، HDR (merge، tone-map)، deblur (Richardson-Lucy، Wiener)، super-resolution کلاسیک و یادگیرنده، شفاف‌سازی مه/نور کم.
آزمون: PSNR/SSIM در برابر مراجع.

## گام 13.6 stitching و کالیبراسیون
تحویلی: panorama (تطبیق، BA، warp، blend چندباندی، seam finding)، fisheye/omnidirectional، rectification استریو، کالیبراسیون چنددوربینه، Charuco.
آزمون: داده‌ی مصنوعی با حقیقت زمین.

## گام 13.7 بارکد، QR و marker
تحویلی: QR (همه‌ی نسخه‌ها، تصحیح خطا، حالت‌های رمز)، Data Matrix، PDF417، Aztec، Code128/39/93، EAN/UPC، ITF، Codabar، ArUco/AprilTag (خانواده‌ها)، تولید و تشخیص.
آزمون: ۱۰۰۰ تصویر با نویز/کجی/تاری؛ نرخ موفقیت ثبت؛ مقایسه با مرجع.

## گام 13.8 توصیف‌گر و تطبیق
تحویلی: SIFT-مفهومی، ORB/BRIEF/BRISK/AKAZE-مفهومی، SURF-مفهومی (با بررسی پتنت)، ANN (FLANN-مانند، HNSW)، تطبیق یادگیرنده (SuperPoint-مانند + LightGlue/LoFTR-مانند)، توصیف‌گرهای دودویی و اعشاری.
آزمون: benchmark تطبیق (inlier ratio)؛ سرعت.

## گام 13.9 یادگیری ماشین کلاسیک
تحویلی: SVM (کرنل‌ها)، k-means/GMM/DBSCAN، random forest، GBDT، PCA/LDA/t-SNE/UMAP-مفهومی، KNN، logistic/linear، naive Bayes، HOG، Haar-like cascade (ساخت و آموزش).
آزمون: تفاضلی با مراجع روی داده‌ی استاندارد؛ gradcheck برای بخش‌های مشتق‌پذیر.

## گام 13.10 عملیات مشتق‌پذیر و هندسه‌ی Lie
تحویلی: همه‌ی عملیات تصویر (warp، فیلتر، رنگ، مورفولوژی نرم) با backward، grid-sample، روتین‌های دوربین (مدل‌های pinhole/fisheye/لنز)، Lie groups (SO3/SE3/Sim3)، فاصله‌های ژئودزیک.
آزمون: gradcheck ۱۰۰٪.

## گام 13.11 پذیرش فاز 13
- هر زیرمجموعه: درستی در تلرانس، سرعت ≥ مرجع؛ گزارش benchmarks/results/classical.md.
