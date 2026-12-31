import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  Archive, ArrowRight, Bell, BookOpen, ChartColumn, Database, FolderDown,
  History, Layers, Library, Search, Settings, Terminal, UserRound, X,
} from "lucide-react";
import "./Guide.css";

const icons = [FolderDown, Layers, Library, History, Archive, Settings, Database, Bell, UserRound, Terminal, ChartColumn, BookOpen, Database, History, ChartColumn, Settings];
type Translate = (en: string, ar: string, ru: string) => string;

function instructions(t: Translate): Record<number, string[]> {
  return {
    12: [
      t("Search Models, Datasets or Spaces. Analyze a branch or tag to pin its commit. The card opens as plain text. New downloads default to Project Folder (contents placed directly inside <dir>/<project>/), with optional Owner / Project, Separate Revisions (full ID, 12-character short ID, or branch/tag + short ID with collision extension), and Legacy Layout modes. Enable Use selected folder directly to avoid adding any wrapper folder. The final path is previewed before download and operational bindings live in SQLite.","ابحث في النماذج والبيانات والمساحات. حلّل الفرع أو الوسم لتثبيت المراجعة. تُعرض البطاقة كنص. يعتمد الوضع الافتراضي للتنزيلات الجديدة على مجلد المشروع مباشرة (<dir>/<project>/) مع أوضاع اختيارية: المالك / المشروع، ومجلد مستقل لكل مراجعة (معرّف كامل أو مختصر 12 خانة أو اسم المرجع مع اختصار آمن عند التصادم)، والتخطيط القديم. فعّل «استخدام المجلد المحدد مباشرة» لتجنب إضافة أي غلاف. يظهر المسار النهائي قبل التنزيل وتُحفظ الروابط التشغيلية في قاعدة SQLite.","Найдите модель, данные или Space. Анализ закрепляет коммит. По умолчанию новые загрузки используют папку проекта напрямую (<dir>/<project>/), также доступны режимы Владелец / Проект, Отдельные ревизии (полный ID, короткий ID или ветка/тег + короткий ID) и Прежняя структура. Можно выбрать использование указанной папки напрямую. Итоговый путь показан заранее, а привязки хранятся в SQLite."),
      t("Filters change visibility. Choose Only matching before downloading. Verify and import checks the selected files without changing them.","التصفية تغيّر العرض. اختر «المطابق فقط» قبل التنزيل. فحص المجلد واستيراده يتحقق من الملفات المحددة دون تعديلها.","Фильтры меняют видимость. Нажмите «Только совпадения». Импорт проверяет файлы без изменений."),
      t("Connect a read token in Accounts. Watch checks branches while open. Native transfers support limits and resume. The optional hf CLI requires the default folder, full commit ID and unlimited speed.","أضف رمز قراءة من الحسابات. المتابعة تفحص الفروع أثناء التشغيل. يدعم التنزيل الداخلي الاستئناف وتحديد السرعة. يتطلب hf CLI المجلد الافتراضي ومعرّف الالتزام الكامل وسرعة غير مقيدة.","Укажите токен чтения в аккаунтах. Наблюдение работает при открытом приложении. Для hf CLI нужны стандартная папка, полный ID коммита и безлимитная скорость.")],
    13: [t("Review download states and errors by provider.","راجع حالات التنزيل والأخطاء حسب المنصة.","Проверяйте ошибки загрузок по платформам.")],
    14: [t("Compare completed transfers and open history to export.","قارن التنزيلات المكتملة وافتح السجل للتصدير.","Сравните загрузки и откройте историю для экспорта.")],
    15: [t("Hide or reorder shortcuts inside each section. All four sidebar sections (Workspace, GitHub, Hugging Face, Preferences) start collapsed by default and remember your last expanded/collapsed selection. Use the Toggle Sidebar button next to Menu to fold or reopen the entire sidebar.","أخفِ الاختصارات أو رتّبها داخل كل قسم. تبدأ أقسام البار الأيسر الأربعة (مساحة العمل، GitHub، Hugging Face، التفضيلات) مطويةً افتراضيًا مع تذكر آخر اختيار لفتح أو طي كل قسم. استخدم زر طي الشريط بجوار القائمة لإخفاء أو فتح الشريط بالكامل.","Скройте или переместите пункты внутри разделов. Все четыре раздела боковой панели (Рабочая область, GitHub, Hugging Face, Параметры) по умолчанию свёрнуты, но последнее состояние пользователя сохраняется. Кнопка сворачивания панели расположена рядом с «Меню».")],
    0: [
      t("Automatic detects the platform from the URL. Use queue order, priority or local scheduling while the app is open.","يحدد الوضع التلقائي المنصة من الرابط. اختر ترتيب الطابور أو الأولوية أو الجدولة أثناء تشغيل البرنامج.","Платформа определяется по ссылке. Выберите очередь, приоритет или время при открытом приложении."),
      t("Paste owner/repo, a GitHub releases URL or a public release asset link, then choose Analyze. Use Import for a saved list of links.",
        "الصق اسم المستودع بصيغة owner/repo أو رابط الإصدارات أو رابط ملف إصدار عام ثم اختر «تحليل». استخدم «استيراد» لإضافة قائمة روابط محفوظة.",
        "Вставьте owner/repo, ссылку на релизы GitHub или публичный файл релиза и запустите анализ. Для списка ссылок выберите импорт."),
      t("For different files per channel, choose All releases · selective. Select Windows and source for stable releases, then just source for pre-releases. Apply rules and check the file list.",
        "لاختيار ملفات مختلفة حسب نوع الإصدار، اختر «كل الإصدارات · ملفات محددة». حدّد مثلًا Windows والمصدر للمستقرة والمصدر فقط للتجريبية. طبّق القواعد وراجع الملفات.",
        "Для разных наборов файлов выберите все релизы с выбором файлов. Например, отметьте Windows и исходники для стабильных версий и только исходники для предварительных. Примените правила и проверьте список."),
      t("Choose the destination and preview the folders. Repositories without published releases default to {ProjectName} - Source (for example TinyASR - Source.zip). Keep one folder per release or turn it off for a flat layout. Enable compression for Zip, 7z, tar.gz or tar.xz. Leave free space for the files and the archive.",
        "اختر وجهة الحفظ وعاين المجلدات. تستخدم المستودعات دون إصدارات منشورة النمط {ProjectName} - Source (مثل TinyASR - Source.zip). اترك مجلدًا لكل إصدار أو عطّل الخيار لجمع الملفات. فعّل الضغط واختر Zip أو 7z أو tar.gz أو tar.xz. اترك مساحة للملفات والأرشيف معًا.",
        "Выберите папку и проверьте структуру. Для репозиториев без релизов используется шаблон {ProjectName} - Source (например TinyASR - Source.zip). Для хранения без отдельных папок отключите группировку по релизам. При сжатии в Zip, 7z, tar.gz или tar.xz оставьте место и для файлов, и для архива."),
      t("Start the download. To add another project, press + above the workspace. If GitHub limits API requests, a permanent public asset link can fetch one file with local checks only.",
        "ابدأ التنزيل. لإضافة مشروع آخر اضغط + أعلى مساحة العمل. عند نفاد حصة GitHub API يمكنك استخدام رابط دائم لملف إصدار عام لتنزيله مع تحقق محلي فقط.",
        "Начните загрузку. Кнопка + над рабочей областью добавит другой проект. Если лимит GitHub API исчерпан, постоянная ссылка на публичный файл позволит скачать его с локальной проверкой."),
    ],
    1: [
      t("Choose Sequential for one active project or Parallel to set a project limit. Multi-file jobs group files into collapsible folders while pinning active transfers above the list. Project tabs display live batch progress across pages, and sizes use unified binary units (B, KiB, MiB, GiB, TiB) with two decimal places. Completed cards record start time, finish time, total duration, active transfer time and average speed.",
        "اختر «بالتتابع» لمشروع واحد أو «بالتوازي» وحدّد عدد المشاريع. تجمع المهام متعددة الملفات الملفات في مجلدات قابلة للطي مع تثبيت الملفات النشطة أعلى القائمة. تعرض تبويبات المشروعات تقدم الدفعة المباشر أثناء تصفح الصفحات الأخرى، وتُوحّد الأحجام بوحدات ثنائية (B وKiB وMiB وGiB وTiB) بمنزلتين عشريتين. تحفظ البطاقات المكتملة وقت البدء والانتهاء والمدة الإجمالية وزمن النقل النشط ومتوسط السرعة.",
        "Выберите последовательный режим или задайте число параллельных проектов. Многофайловые задачи группируются в сворачиваемые папки, а активные файлы закреплены сверху. Вкладки проектов показывают прогресс в любых разделах. Размеры унифицированы (B, KiB, MiB, GiB, TiB, два знака). Завершённые карточки хранят время начала и окончания, общую и активную длительность и среднюю скорость."),
      t("Pause a job to resume it later, or pause the entire queue. After a connection drop, keep the partial files in place. A changed file or a server without range support may require a fresh download.",
        "أوقف مهمة مؤقتًا لاستئنافها لاحقًا أو أوقف الطابور كله مؤقتًا. اترك الملفات الجزئية في مكانها عند انقطاع الاتصال. إذا تغيّر الملف أو لم يدعم الخادم الاستئناف، قد يبدأ من جديد.",
        "Приостановите отдельную задачу или всю очередь. При обрыве связи оставьте частичные файлы на месте. Если файл изменился или сервер не поддерживает диапазоны, загрузка может начаться заново."),
      t("After restarting, use Recover interrupted downloads for missing jobs. Finalizing means the app is preparing the output. Save other work before enabling shutdown after success.",
        "بعد إعادة التشغيل استخدم «استعادة التنزيلات المنقطعة» للمهام الغائبة. تعني مرحلة الإنهاء أن التطبيق يجهّز الناتج. احفظ أعمالك قبل تفعيل إيقاف تشغيل الحاسوب عند نجاح الطابور.",
        "После перезапуска восстановите прерванные загрузки, если их нет в очереди. На этапе завершения идёт подготовка файлов. Перед выключением компьютера после успешной загрузки сохраните работу."),
    ],
    2: [
      t("Choose Update or Smart Archive Update and select the project folder. Scan and verify, select missing or damaged files, then review the preview. New copies appear beside your originals. Use Create folder shortcut in the portable app for the next check.",
        "اختر تحديث أو التحديث الذكي للأرشيف وحدّد مجلد المشروع. افحص الملفات ثم حدّد الناقص والتالف وراجع المعاينة. تُحفظ نسخ جديدة بجوار الأصل. في النسخة المحمولة يمكنك إنشاء اختصار داخل المجلد للفحص لاحقًا.",
        "Выберите обновление архива и папку проекта. Проверьте файлы, отметьте недостающие или повреждённые и просмотрите изменения. Новые копии сохраняются рядом с оригиналами. В переносной версии создайте ярлык в папке."),
      t("Open a project to see its releases, folders and report. Use Update, Verify (read-only), Repair (pinned revision), Open Folder, Import / Link Folder, or Organize Existing Repository to flatten redundant wrapper folders safely using local renames and full SHA-256 verification without re-downloading. To register an existing archive, choose Import or reindex and select the folder containing the app’s archives.",
        "افتح المشروع للاطلاع على إصداراته ومجلداته وتقريره. استخدم «تحديث» و«تحقق» (للقراءة فقط) و«إصلاح» (ضمن المراجعة المثبتة) و«فتح المجلد» و«استيراد / ربط مجلد» و«تنظيم مجلد مستودع قائم» لإزالة أغلفة التغليف الزائدة بأمان عبر إعادة تسمية محلية وفحص SHA-256 كامل دون إعادة تنزيل. لتسجيل أرشيف موجود اختر «استيراد أو إعادة فهرسة» وحدّد المجلد الذي يحتوي على أرشيفات التطبيق.",
        "Откройте проект для просмотра релизов, папок и отчёта. Используйте «Обновление», «Проверка» (только чтение), «Восстановление», «Открыть папку», «Привязать папку» и «Организация папки репозитория» для безопасного удаления лишней вложенности без повторной загрузки. Для импорта или переиндексации укажите папку с архивами приложения."),
      t("Run a library scan to check saved files. Repair in a new copy keeps the damaged version for inspection. Matching hashes identify duplicate content without deleting it.",
        "شغّل فحص المكتبة للتحقق من الملفات. خيار «إصلاح في نسخة جديدة» يحتفظ بالنسخة التالفة للمراجعة. تُظهر البصمات المتطابقة الملفات المكررة دون حذفها.",
        "Запустите проверку библиотеки. Восстановление в новой копии сохраняет повреждённый оригинал. Совпадение хешей показывает дубликаты без удаления."),
      t("Remove a project or clear the library after confirmation. These cleanup actions leave files and history in place. Undo restores the last group of removed entries.",
        "أزل مشروعًا أو امسح المكتبة بعد التأكيد. يبقى السجل والملفات على القرص عند تنظيف المكتبة. يعيد «تراجع عن الإزالة» آخر مجموعة أزلتها.",
        "Подтвердите удаление проекта из списка или очистку библиотеки. Файлы и история сохранятся. Отмена вернёт последнюю группу удалённых записей."),
    ],
    3: [
      t("Search by repository, version or path. Filter by status to review failed jobs, inspect the error and retry after resolving it. Export the results for a report.",
        "ابحث بالمستودع أو الإصدار أو المسار. صفِّ النتائج حسب الحالة لمراجعة العمليات الفاشلة وفهم الخطأ ثم أعد المحاولة بعد معالجته. صدّر النتائج للحصول على تقرير.",
        "Ищите по репозиторию, версии или пути. Отфильтруйте неудачные задачи, устраните причину ошибки и повторите попытку. Экспортируйте результаты для отчёта."),
      t("Select individual entries or a page for targeted cleanup. Clear history covers all pages, including filtered-out entries, except queued jobs. Check the confirmation before continuing.",
        "حدّد عمليات بعينها أو صفحة كاملة لتنظيف جزئي. يشمل مسح السجل كل الصفحات حتى ما أخفاه البحث، ويستثني مهام الطابور. راجع رسالة التأكيد أولًا.",
        "Выберите записи или текущую страницу для частичной очистки. Полная очистка затрагивает все страницы, даже скрытые фильтром, кроме задач очереди. Проверьте подтверждение."),
      t("Undo a cleanup from History. The library and files are independent. Removing files from disk is a separate action outside this undo.",
        "تراجع عن تنظيف السجل من القسم نفسه. تبقى المكتبة والملفات مستقلة. حذف الملفات فعليًا من القرص عملية منفصلة لا يشملها هذا التراجع.",
        "Отмените очистку в самой истории. Библиотека и файлы хранятся отдельно. Удаление с диска — отдельное действие, которое эта кнопка не отменяет."),
    ],
    4: [
      t("Choose a profile, then narrow releases by date, version, newest stable, last N or manual selection. Set architecture and file categories. A regex override replaces file rules, so check the preview.",
        "اختر قالب التنزيل ثم قيّد الإصدارات بالتاريخ أو النسخة أو آخر مستقر أو عدد محدد أو اختيار يدوي. حدّد المعمارية وفئات الملفات. راجع المعاينة عند استبدال قواعد الملفات بتعبير منتظم.",
        "Выберите профиль, даты, версии, последнюю стабильную версию, последние N или ручной выбор. Задайте архитектуру и типы файлов. После замены правил регулярным выражением проверьте результат."),
      t("Keep the original project name, choose Title Case or enter a custom name. The template {ProjectName} v{Version} places the version after the project name.",
        "احتفظ باسم المشروع الأصلي أو اختر Title Case أو اكتب اسمًا مخصصًا. يضع القالب {ProjectName} v{Version} رقم الإصدار بعد اسم المشروع.",
        "Сохраните исходное имя, выберите Title Case или укажите своё. Шаблон {ProjectName} v{Version} добавляет версию после названия проекта."),
      t("Name and save the preset. Select its name to apply it to a new download. Saving with the same name replaces that preset.",
        "اكتب اسم القالب واحفظه. اضغط الاسم لتطبيقه على تنزيل جديد. الحفظ بالاسم نفسه يستبدل القالب السابق.",
        "Назовите и сохраните шаблон. Нажмите его имя для новой загрузки. При сохранении под тем же именем шаблон заменяется."),
    ],
    5: [
      t("Set 1–6 simultaneous downloads and 1–6 connections per release for new jobs. A speed limit of 0 removes the cap. Large files with published hashes may then use parallel ranges.",
        "اضبط عدد التنزيلات المتزامنة والاتصالات لكل إصدار بين 1 و6 للمهام الجديدة. اجعل حد السرعة صفرًا لإلغائه. قد تُقسّم الملفات الكبيرة ذات البصمة المنشورة عندها إلى أجزاء متوازية.",
        "Для новых задач задайте от 1 до 6 загрузок и от 1 до 6 соединений на релиз. Ноль снимает ограничение скорости. Тогда крупные файлы с опубликованным хешем могут загружаться по частям параллельно."),
      t("Use resource saving to reduce compression load. Set library and update check intervals in minutes. Zero disables the corresponding periodic check. Choose language, gradient and light or dark mode in the title bar.",
        "فعّل توفير الموارد لتخفيف حمل الضغط. اضبط فترات فحص المكتبة والتحديثات بالدقائق. الصفر يعطّل الفحص الدوري المقابل. غيّر اللغة والتدرج والمظهر الداكن أو الفاتح من شريط العنوان.",
        "Включите экономию ресурсов для снижения нагрузки при сжатии. Укажите интервалы проверок в минутах. Ноль отключает соответствующую проверку. Язык, градиент и тему можно изменить в заголовке окна."),
      t("Export settings and presets before replacing them. Import keeps your current destination, queue and accounts. Restart to apply imported language and colors.",
        "صدّر الإعدادات والقوالب قبل استبدالها. يحتفظ الاستيراد بمجلد الحفظ الحالي والطابور والحسابات. أعد التشغيل لتطبيق اللغة والألوان المستوردة.",
        "Перед заменой экспортируйте настройки и шаблоны. Импорт сохраняет папку назначения, очередь и аккаунты. Перезапустите приложение для смены языка и цветов."),
    ],
    6: [
      t("Enter a repository or list users and organizations separated by commas. Filter and select repositories, then choose an archive destination. Multiple repositories are processed in sequence.",
        "أدخل مستودعًا أو اكتب أسماء المستخدمين والمؤسسات مفصولة بفاصلة إنجليزية. صفِّ المستودعات وحدّد المطلوب واختر وجهة للأرشفة. تُعالج المستودعات بالتتابع.",
        "Введите репозиторий или перечислите пользователей и организации через запятую. Отфильтруйте и выберите репозитории и папку назначения. Копирование идёт по очереди."),
      t("For an editable copy later, save full Git history with Git for Windows and clone the local Repository.git mirror into a new folder. Run again to fetch changes. Submodule content and Git LFS objects require separate handling.",
        "لحفظ سجل Git الكامل ثبّت Git for Windows. استنسخ المرآة المحلية Repository.git في مجلد جديد إذا أردت نسخة قابلة للتعديل. أعد الأرشفة لجلب التغييرات. تحتاج الوحدات الفرعية وملفات Git LFS إلى معالجة مستقلة.",
        "Для полной истории установите Git for Windows. Чтобы редактировать файлы, клонируйте локальное зеркало Repository.git в новую папку. Повторный запуск обновит зеркало. Содержимое подмодулей и Git LFS сохраняется отдельно."),
      t("For a snapshot, select a branch, tag or commit. Leave paths empty for Source.zip or enter one path per line, such as docs/*.md. Save offline pages to read release notes locally. Asset links still require internet access.",
        "لنسخة من المصدر اختر فرعًا أو وسمًا أو معرّف تعديل. اترك المسارات فارغة للحصول على Source.zip أو أدخل كل مسار في سطر مثل docs/*.md. احفظ الصفحات دون اتصال لقراءة الملاحظات محليًا. روابط الملفات تحتاج الإنترنت.",
        "Для снимка выберите ветку, тег или коммит. Оставьте пути пустыми для Source.zip или введите по одному на строку, например docs/*.md. Локальные страницы сохраняют заметки о релизах. Ссылкам на файлы нужен интернет."),
    ],
    7: [
      t("After analyzing a repository choose Watch, or add it here with the current rules. Each project retains its options. Mark favorites and compare the saved release with the latest match before downloading.",
        "اختر «متابعة» بعد تحليل المستودع أو أضفه هنا بالقواعد الحالية. لكل مشروع خياراته المحفوظة. حدّد المفضلة وقارن الإصدار المحفوظ بأحدث إصدار مطابق قبل التنزيل.",
        "Добавьте проект после анализа или сохраните его с текущими правилами. У каждого проекта свои параметры. Отметьте избранное и сравните сохранённый релиз с новым перед загрузкой."),
      t("Check now or schedule daily, weekly or monthly checks. The app checks while open and catches up on launch. Enable automatic downloads per project or skip a release. Review retention cleanup carefully before permanent deletion.",
        "افحص الآن أو اختر فحصًا يوميًا أو أسبوعيًا أو شهريًا. يعمل الفحص أثناء فتح التطبيق ويستدرك المواعيد الفائتة عند التشغيل. فعّل التنزيل التلقائي أو تجاهل إصدارًا. راجع النسخ القديمة قبل حذفها نهائيًا.",
        "Запустите проверку вручную или по расписанию на день, неделю или месяц. Пропущенные проверки выполняются при запуске. Настройте автозагрузку или пропустите релиз. Проверьте устаревшие копии перед окончательным удалением."),
      t("For a public website, use a direct HTTPS link or filter links on a static page. The server must provide ETag or Last-Modified. Files are limited to 2 GiB. You can specify SHA-256 and one file to extract from Zip or tar.gz.",
        "لمتابعة موقع عام استخدم رابط HTTPS مباشرًا أو رشّح روابط صفحة ثابتة. يشترط أن يوفّر الخادم ETag أو Last-Modified. الحد 2 GiB للملف. يمكنك إدخال بصمة SHA-256 واسم ملف لاستخراجه من Zip أو tar.gz.",
        "Для публичного сайта укажите прямую ссылку HTTPS или фильтр на статической странице. Нужен ETag или Last-Modified. Лимит файла составляет 2 GiB. Можно указать SHA-256 и имя файла для извлечения из Zip или tar.gz."),
    ],
    8: [
      t("For a private repository, select a fine-grained token with read access to its contents. Verify and save it in Windows Credential Manager. Selecting another account affects new API requests.",
        "لمستودع خاص، استخدم رمز وصول محدود الصلاحيات يسمح بقراءة محتويات المستودع المطلوب. تحقّق منه واحفظه في مدير بيانات اعتماد Windows. تبديل الحساب يطبّق على طلبات API الجديدة.",
        "Для частного репозитория используйте токен с правом чтения его содержимого. Проверьте и сохраните его в диспетчере учётных данных Windows. Смена аккаунта применяется к новым запросам API."),
      t("OAuth uses the registered app by default. Advanced settings are for forks. Request a device code and enter it only at github.com/login/device. Review permissions. The repo scope includes write access.",
        "يستخدم OAuth التطبيق المسجّل تلقائيًا. الإعدادات المتقدمة مخصّصة للنسخ المتفرعة. اطلب الرمز وأدخله فقط في github.com/login/device. راجع الأذونات، فصلاحية repo تشمل الكتابة.",
        "Для OAuth используется зарегистрированное приложение. Дополнительные настройки предназначены для форков. Запросите код устройства и введите его только на github.com/login/device. Проверьте разрешения. Область repo включает запись."),
      t("Check the local expiry time when available. Eligible OAuth sessions renew automatically. If prompted, sign in again. Refresh the quota for reset times. Check repository permissions on access errors. Local sign-out stops renewal on this device. Revoke access separately on GitHub.",
        "راجع وقت الانتهاء المحلي عند توفره. يتجدد OAuth تلقائيًا عند دعمه. أعد تسجيل الدخول عند الطلب. حدّث الحصة لمراجعة موعد التجدد وتحقّق من الصلاحيات عند رفض الوصول. تسجيل الخروج محليًا يوقف التجديد على الجهاز. إلغاء التفويض على GitHub يتم بشكل منفصل.",
        "Проверьте местное время истечения, если оно доступно. Поддерживаемые сеансы OAuth продлеваются автоматически. При необходимости войдите снова. Обновите квоту и проверьте права при отказе. Локальный выход останавливает продление. Отозвать доступ можно отдельно на GitHub."),
    ],
    9: [
      t("Install GitHub CLI for these optional tools. Check the account and repository. The selected account takes priority over the environment token and the local gh session.",
        "ثبّت GitHub CLI لاستخدام هذه الأدوات الاختيارية. راجع الحساب والمستودع. للحساب المحدد أولوية على رمز البيئة ثم جلسة gh المحلية.",
        "Для дополнительных инструментов установите GitHub CLI. Проверьте аккаунт и репозиторий. Выбранный аккаунт имеет приоритет перед токеном среды и локальной сессией gh."),
      t("Browse branches, issues, pull requests, Actions runs and installed extensions. Use the read path for API queries. Review an automation command before using it in PowerShell.",
        "اعرض الفروع والمشكلات وطلبات الدمج وتشغيلات Actions والإضافات المثبتة. استخدم مسار القراءة لاستعلامات API. راجع أمر الأتمتة قبل استعماله في PowerShell.",
        "Просматривайте ветки, задачи, запросы на слияние, запуски Actions и расширения. Для API укажите путь чтения. Проверяйте команды автоматизации перед запуском в PowerShell."),
      t("Creating a branch, changing an issue or pull request, and rerunning or cancelling Actions affect GitHub directly. Check the target before confirming within two minutes. Inspect the remote status before retrying.",
        "إنشاء فرع أو تعديل مشكلة أو طلب دمج أو إعادة تشغيل مهمة أو إلغاؤها يغيّر GitHub فعليًا. راجع الهدف قبل التأكيد خلال دقيقتين. افحص الحالة على GitHub قبل تكرار الطلب.",
        "Создание ветки, изменение задачи или запроса на слияние, повторный запуск и отмена Actions меняют данные GitHub. Проверьте цель до подтверждения в течение двух минут. Перед повтором проверьте состояние на GitHub."),
    ],
    10: [
      t("Choose a project and the last 7, 30 or 90 days, or all time. Statistics use the visible history and local start date. Completion is the share of recorded jobs that finished successfully.",
        "اختر مشروعًا وآخر 7 أو 30 أو 90 يومًا أو كل الفترات. تعتمد الإحصائيات على السجل الظاهر وتاريخ البدء المحلي. نسبة الإنجاز هي نسبة العمليات المكتملة بنجاح من العمليات المسجّلة.",
        "Выберите проект и период за 7, 30, 90 дней или всё время. Статистика учитывает видимую историю и местную дату начала. Доля завершённых задач отражает успешные операции."),
      t("Switch the activity chart between file size and completed jobs. Hover over or focus a bar for its dates and totals. Sizes reflect completed files before compression. Repeated jobs count separately.",
        "بدّل مخطط النشاط بين الحجم والعمليات المكتملة. مرّر المؤشر على عمود أو انتقل إليه بلوحة المفاتيح لعرض فترته وإجمالياته. الحجم للملفات المكتملة قبل الضغط. تُحتسب العمليات المكررة منفصلة.",
        "Переключите график между объёмом и завершёнными задачами. Наведите курсор на столбец или выберите его клавиатурой для просмотра дат и итогов. Объём учитывается до сжатия. Повторы считаются отдельно."),
      t("Use the status ring to distinguish errors, cancellations and unfinished work. Click a column title to sort the table, or a project name to filter the whole dashboard.",
        "استخدم الحلقة للتمييز بين الفشل والإلغاء والعمل غير المكتمل. اضغط عنوان عمود لترتيب الجدول أو اسم المشروع لتصفية اللوحة كلها.",
        "Кольцо показывает ошибки, отмены и незавершённые операции. Заголовки столбцов сортируют таблицу, название проекта фильтрует всю панель."),
    ],
  };
}

const normalize = (text: string) => text.toLowerCase().normalize("NFKD")
  .replace(/\p{M}|ـ/gu, "").replace(/ى/g, "ي");

export default function Guide({ navigate, labels }: { navigate: (k: number) => void; labels: string[] }) {
  const { i18n } = useTranslation();
  const t: Translate = (en, ar, ru) => i18n.language === "ar" ? ar : i18n.language === "ru" ? ru : en;
  const [search, setSearch] = useState("");
  const [current, setCurrent] = useState(0);
  const steps = instructions(t);
  const terms = normalize(search.trim()).split(/\s+/);
  const groups = [
    { title: t("Download", "التنزيل", "Загрузка"), ids: [0,12,4,1] },
    { title: t("Manage", "الإدارة", "Управление"), ids: [2,3,7,10,13,14] },
    { title: t("Configure", "أدوات وخيارات", "Инструменты"), ids: [6,8,9,5,15] },
  ].map(group => ({
    ...group,
    ids: group.ids.filter(id => {
      const text = normalize([group.title, labels[id], ...steps[id]].join(" "));
      return terms.every(term => text.includes(term));
    }),
  })).filter(group => group.ids.length);
  const matches = groups.flatMap(group => group.ids);
  const topic = matches.includes(current) ? current : matches[0];
  const ActiveIcon = icons[topic];
  const placeholder = t("Search topics or steps", "ابحث في الأقسام أو الخطوات", "Поиск по разделам и шагам");
  const reset = t("Clear search", "مسح البحث", "Очистить поиск");

  return (
    <div className="gra-guide">
      <div className="guide-tools">
        <div className="guide-search">
          <Search size={17} />
          <input type="text" value={search} aria-label={placeholder} placeholder={placeholder}
            onChange={e => setSearch(e.target.value)} onKeyDown={e => { if (e.key === "Escape") setSearch(""); }} />
          {search && <button aria-label={reset} title={reset} onClick={() => setSearch("")}><X size={16} /></button>}
        </div>
        <small role="status">{t("Topics", "الموضوعات", "Темы")} · {matches.length} / {Object.keys(steps).length}</small>
      </div>
      {topic === undefined ? (
        <div className="guide-empty">
          <Search size={32} />
          <h3>{t("No matching topics", "لا توجد موضوعات مطابقة", "Подходящих тем нет")}</h3>
          <button onClick={() => setSearch("")}>{reset}</button>
        </div>
      ) : (
        <>
          <div className="guide-map">
            <div className="guide-hub">
              <BookOpen size={27} />
              {t("Topic map", "خريطة الدليل", "Карта тем")}
            </div>
            <div className="guide-branches">
              {groups.map(group => (
                <div className="guide-branch" key={group.title}>
                  <strong>{group.title}</strong>
                  <div className="guide-topics">
                    {group.ids.map(id => {
                      const Icon = icons[id];
                      return <button key={id} onClick={() => setCurrent(id)}
                        aria-pressed={id === topic} aria-controls="guide-steps">
                        <Icon size={16} />{labels[id]}
                      </button>;
                    })}
                  </div>
                </div>
              ))}
            </div>
          </div>
          <div className="guide-details" id="guide-steps">
            <div className="guide-heading">
              <h3><ActiveIcon size={22} />{labels[topic]}</h3>
              <button className="primary" onClick={() => navigate(topic)}>
                {t("Open section", "فتح القسم", "Открыть раздел")}<ArrowRight size={17} />
              </button>
            </div>
            <ol key={topic}>
              {steps[topic].map((line, index) =>
                <li key={index}>
                  <span aria-hidden="true">{new Intl.NumberFormat(i18n.language).format(index + 1)}</span>
                  <div>{line}</div>
                </li>)}
            </ol>
          </div>
        </>
      )}
    </div>
  );
}
