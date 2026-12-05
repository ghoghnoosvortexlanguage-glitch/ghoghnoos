# متنی که باید به CLAUDE.md اضافه شود

Claude زبان ۱: پیش از تغییر، `CLAUDE.md` را در `_backup/<تاریخ>-claude-md/CLAUDE.md` کپی کن. سپس این بخش را **بلافاصله بعد از خط اول توضیح**
(«تو معمار و برنامه‌نویس اصلی…») اضافه کن. هیچ قاعده‌ی موجود را حذف یا عوض نکن.

---

```markdown
## طرح اصلی ساخت کامل (همیشه اول این را بخوان)
- `prompts/master/MASTER_PROMPT.md` قانون کار است: پروتکل «فراموش نکن»، قواعد، پروتکل «قابلیت، نه کپی»، ترتیب کار، Definition of Done.
- شروع هر نشست: MASTER_PROMPT ← این فایل ← `docs/NEXT.md` ← `prompts/master/CHECKLIST.md` ← فایل ترک فعال در `prompts/master/tracks/`.
- پایان هر نشست: `scripts/ci.sh`، `docs/PROGRESS.md`، تیک در CHECKLIST (فقط با تست سبز)، بازنویسی `docs/NEXT.md`، کامیت، گزارش فارسی.
- فایل‌های `prompts/00` تا `prompts/19` تاریخی‌اند و جزئیاتشان در ترک‌های `prompts/master/tracks/` ادغام شده؛ اگر تضاد بود، ترک برنده است.
```
