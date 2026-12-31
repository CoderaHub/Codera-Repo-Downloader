import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  Archive, ArrowRight, Bell, BookOpen, ChartColumn, Database, FolderDown,
  Globe, History, Layers, Library, Search, Settings, Terminal, UserRound, X,
} from "lucide-react";
import "./Guide.css";

const icons = [FolderDown, Layers, Library, History, Archive, Settings, Database, Bell, UserRound, Terminal, ChartColumn, BookOpen, Globe, History, ChartColumn, Settings, Bell];
type Translate = (en: string, ar: string, ru: string) => string;

function instructions(t: Translate): Record<number, string[]> {
  return {
    12: [
      t(
        "Use the three explorer tabs (Models, Datasets, Spaces) to search Hugging Face, then analyze a branch or tag to pin its exact commit SHA. The repository card opens as plain text. Check individual files or filter and press Only matching. Hidden selections must be cleared or brought back into view before queueing. For tracking branch/tag updates, use the dedicated Hugging Face Watchlist in the sidebar.",
        "استخدم تبويبات المستكشف الثلاثة (النماذج، البيانات، المساحات) للبحث في Hugging Face ثم حلّل فرعًا أو وسمًا لتثبيت معرّف الالتزام الكامل (SHA). تُعرض بطاقة المستودع كنص عادي. حدّد الملفات يدويًا أو صفّها واضغط «المطابق فقط»، مع إلزامية إظهار أو مسح أي اختيار مخفي قبل الإضافة للطابور. ولمتابعة تحديثات الفروع والوسوم استخدم صفحة «متابعة Hugging Face» المستقلة في البار الأيسر.",
        "Используйте три вкладки (Модели, Данные, Пространства) для поиска на Hugging Face и анализируйте ветку или тег, чтобы закрепить точный коммит (SHA). Карточка открывается как обычный текст. Отмечайте файлы вручную или через «Только совпадения». Для отслеживания обновлений используйте отдельный раздел «Наблюдение Hugging Face» в боковой панели.",
      ),
      t(
        "Choose one of four folder layouts (with live destination preview before download): Project Folder (new default: contents directly inside <dir>/<project>/), Owner / Project, Separate Revisions (full ID, 12-char short ID, or branch/tag + short ID with automatic collision extension), or Legacy Layout. Enable Use selected folder directly to add zero wrapper folders and prevent duplicate project nesting.",
        "اختر أحد أوضاع تنظيم المجلدات الأربعة مع معاينة المسار النهائي قبل التنزيل: مجلد المشروع (الافتراضي الجديد: المحتوى مباشرة داخل <dir>/<project>/)، أو المالك / المشروع، أو مجلد مستقل لكل مراجعة (معرّف كامل أو مختصر 12 خانة أو المرجع + المختصر مع تمدد آمن عند التصادم)، أو التخطيط القديم. فعّل «استخدام المجلد المحدد مباشرة» لتجنب إضافة أي غلاف ومنع تكرار اسم المشروع.",
        "Выберите один из четырёх режимов структуры с предпросмотром пути: Папка проекта (по умолчанию: файлы прямо в <dir>/<project>/), Владелец / Проект, Отдельные ревизии (полный ID, короткий ID на 12 символов или ветка/тег + короткий ID с защитой от совпадений) или Прежняя структура. Опция прямого использования папки исключает лишнюю вложенность.",
      ),
      t(
        "Operational bindings are stored in SQLite (hub_roots) instead of placing permanent .codera-revision.json markers inside direct project roots. Enable Verify and import destination to index matching local files without downloading missing ones. Optional Zip output creates a separate copy.",
        "تُحفظ الروابط التشغيلية في قاعدة SQLite (جدول hub_roots) بدلًا من وضع ملفات .codera-revision.json دائمة داخل جذور المشاريع المباشرة. فعّل «فحص مجلد الوجهة واستيراده» لفهرسة الملفات المحلية المطابقة دون تنزيل النواقص، ويبقى الضغط بصيغة Zip نسخة إضافية اختيارية.",
        "Рабочие привязки хранятся в SQLite (таблица hub_roots), а не в постоянных маркерах .codera-revision.json внутри прямых папок проектов. Режим проверки и импорта индексирует совпадающие локальные файлы без загрузки недостающих; дополнительный Zip создаётся отдельной копией.",
      ),
      t(
        "Native Rust transfers support Git blob/LFS verification, speed limits and resume. Public access needs no token; gated repositories use a read token from Accounts. The optional hf CLI requires a separate installation, Legacy Layout, no custom subfolder, owner/repo format, full 40-char commit ID and unlimited speed.",
        "يدعم محرك Rust الأصلي التحقق من بصمات Git blob وLFS وتحديد السرعة والاستئناف. لا يحتاج المحتوى العام إلى رمز، بينما تستخدم المستودعات المقيدة رمز قراءة من «الحسابات». يتطلب عميل hf CLI الاختياري تثبيتًا مستقلًا مع التخطيط القديم، وعدم تخصيص مجلد فرعي، وصيغة owner/repo، ومعرّف التزام كامل (40 خانة)، وسرعة غير مقيدة.",
        "Встроенный движок Rust проверяет Git blob и LFS, поддерживает лимиты скорости и докачку. Для закрытых репозиториев укажите токен чтения в «Аккаунтах». Внешний hf CLI требует отдельной установки, прежней структуры, отсутствия своей подпапки, формата owner/repo, полного ID коммита (40 символов) и безлимитной скорости.",
      ),
    ],
    13: [
      t(
        "Logs sit inside Activity alongside History, Statistics and Reports. Filter entries by All, GitHub or Hugging Face to inspect operational outcomes by platform.",
        "توجد «سجلات الأحداث» داخل قسم النشاط إلى جانب السجل والإحصائيات والتقارير. صفِّ المدخلات حسب الكل أو GitHub أو Hugging Face لمتابعة النتائج لكل منصة.",
        "Журнал находится в разделе «Активность» вместе с историей, статистикой и отчётами. Фильтруйте записи по всем платформам, GitHub или Hugging Face.",
      ),
      t(
        "Each row shows the localized timestamp, platform icon and type badge (Repository, Model, Dataset or Space), and recorded transfer state without internal provider prefixes.",
        "يعرض كل صف الطابع الزمني المحلي وأيقونة المنصة وشارة النوع (مستودع أو نموذج أو بيانات أو مساحة) والحالة المسجّلة دون البادئات الداخلية للمنصة.",
        "Каждая строка показывает местное время, значок платформы, тип (репозиторий, модель, датасет или Space) и статус без внутренних префиксов.",
      ),
      t(
        "Inspect recorded error messages to diagnose failed, cancelled, permission-denied or rate-limited jobs, then retry or re-verify the project from Queue or Library.",
        "راجع نص الخطأ المسجّل لتشخيص العمليات الفاشلة أو الملغاة أو المرفوضة أو المحدودة بالحصة، ثم أعد المحاولة أو التحقق من الطابور أو المكتبة.",
        "Изучайте сообщения об ошибках для диагностики сбоев, отмен, отказов доступа и ограничений квоты, затем повторяйте или проверяйте задачу в очереди или библиотеке.",
      ),
    ],
    14: [
      t(
        "Reports inside Activity summarize completed jobs and total transferred volume separated by GitHub and Hugging Face.",
        "تلخّص «التقارير» داخل النشاط عدد العمليات المكتملة وإجمالي الحجم المنقول مفصولًا بين GitHub وHugging Face.",
        "Отчёты в «Активности» сводят количество завершённых задач и общий объём отдельно по GitHub и Hugging Face.",
      ),
      t(
        "From Library, export an interactive HTML + JSON report with offline search across projects, tags, paths and SHA-256 digests, or open a single project to export its own report.",
        "من المكتبة صدّر تقرير HTML + JSON تفاعليًا قابلًا للبحث دون اتصال حسب المشروع أو الوسم أو المسار أو بصمة SHA-256، أو افتح مشروعًا واحدًا لتصدير تقريره الخاص.",
        "Из библиотеки экспортируйте интерактивный отчёт HTML + JSON с локальным поиском по проектам, тегам, путям и SHA-256 либо отдельный отчёт проекта.",
      ),
      t(
        "Review exported files for local folder paths or private repository names before sharing them externally.",
        "راجع الملفات المصدّرة قبل مشاركتها خارجيًا لأنها قد تتضمن مسارات مجلداتك المحلية أو أسماء المستودعات الخاصة.",
        "Перед отправкой отчётов наружу проверьте наличие локальных путей и имён закрытых репозиториев.",
      ),
    ],
    15: [
      t(
        "All four sidebar sections (Workspace, GitHub, Hugging Face and Preferences) start collapsed by default and remember your last expanded or collapsed selection in localStorage.",
        "تبدأ أقسام البار الأيسر الأربعة (مساحة العمل، GitHub، Hugging Face، التفضيلات) مطويةً افتراضيًا مع تذكّر آخر اختيار للمستخدم عند فتح أو طي كل قسم.",
        "Все четыре раздела боковой панели (Рабочая область, GitHub, Hugging Face и Параметры) по умолчанию свёрнуты, но последнее состояние пользователя сохраняется.",
      ),
      t(
        "Show, hide or reorder shortcuts inside each section from Settings → Navigation (Settings itself stays visible), or right-click the sidebar for Sort Alphabetically and Restore Default Order.",
        "أظهر أو أخفِ أو أعد ترتيب الاختصارات داخل كل قسم من «الإعدادات ← التنقل» (يبقى زر الإعدادات ظاهرًا دائمًا)، أو انقر بزر الفأرة الأيمن على البار لاختيار الترتيب الأبجدي أو استعادة الترتيب الافتراضي.",
        "Скрывайте, показывайте и меняйте порядок пунктов внутри каждого раздела в «Параметры → Навигация» (пункт «Настройки» всегда виден) или через контекстное меню панели.",
      ),
      t(
        "Use Toggle Sidebar next to Menu to fold the panel into icon-only mode. The folded strip preserves the exact same section order, open/closed sections, custom sorting and hover tooltips.",
        "استخدم زر «طي أو توسيع الشريط» بجوار القائمة للتحول إلى وضع الأيقونات فقط. يحافظ الشريط المطوي على نفس ترتيب الأقسام والعناصر وحالة الفتح والطي والتلميحات عند تمرير المؤشر.",
        "Кнопка сворачивания рядом с «Меню» переводит панель в режим значков. В свёрнутом виде полностью сохраняются порядок разделов и пунктов, их состояние и подсказки при наведении.",
      ),
    ],
    0: [
      t(
        "Automatic mode detects GitHub or Hugging Face from a pasted URL; for short names select the platform manually. Choose In queue order, Prioritize now or local Schedule (runs while the app is open).",
        "يكتشف الوضع التلقائي منصة GitHub أو Hugging Face من الرابط الملصق، ويمكن اختيار المنصة يدويًا للأسماء المختصرة. اختر «حسب ترتيب الطابور» أو «تقديم الآن» أو «جدولة» بالتوقيت المحلي (أثناء تشغيل التطبيق).",
        "Авторежим определяет GitHub или Hugging Face по ссылке; для коротких имён выберите платформу вручную. Доступны очередь, приоритет и локальное расписание при открытом приложении.",
      ),
      t(
        "Paste owner/repo, a GitHub releases URL or a permanent public release asset link, then select Analyze. Use Import to queue a saved TXT, CSV or JSON list of repositories.",
        "الصق owner/repo أو رابط الإصدارات أو رابط ملف إصدار عام دائم ثم اضغط «تحليل». استخدم «استيراد» لتحميل قائمة مستودعات محفوظة بصيغة TXT أو CSV أو JSON.",
        "Вставьте owner/repo, ссылку на релизы или постоянную ссылку на публичный файл релиза и нажмите «Анализ». Импорт принимает списки TXT, CSV и JSON.",
      ),
      t(
        "Pick a download profile such as All releases · selective to apply separate platform and file-category rules for stable releases and pre-releases. Review the selected files and available space before starting.",
        "اختر قالب تنزيل مثل «كل الإصدارات · ملفات محددة» لتطبيق قواعد منصات وفئات مستقلة للإصدارات المستقرة والتجريبية. راجع الملفات المحددة والمساحة المتاحة قبل البدء.",
        "Выберите профиль, например «Все релизы · выборочно», чтобы задать отдельные правила платформ и файлов для стабильных и предварительных версий. Проверьте список и свободное место.",
      ),
      t(
        "Repositories without published releases default to {ProjectName} - Source (for example Project - Source.zip). Choose one folder per release or a flat layout, and pick None or Zip, 7z, tar.gz, tar.xz (or external WinRAR / 7-Zip for Zip).",
        "تستخدم المستودعات دون إصدارات منشورة النمط {ProjectName} - Source (مثل Project - Source.zip). اختر مجلدًا لكل إصدار أو حفظًا مسطحًا، واضغط الناتج عبر Zip أو 7z أو tar.gz أو tar.xz (أو WinRAR و7-Zip خارجيًا لصيغة Zip).",
        "Репозитории без релизов используют имя {ProjectName} - Source. Можно выбрать отдельную папку на релиз или плоскую структуру и сжатие Zip, 7z, tar.gz, tar.xz (или внешние WinRAR / 7-Zip для Zip).",
      ),
      t(
        "Press + in the top tab bar to analyze another project without interrupting running jobs. When GitHub API quota is exhausted, a permanent public release asset URL can still download with local hash checks.",
        "اضغط + في شريط التبويبات العلوي لتحليل مشروع آخر دون تعطيل التنزيلات الجارية. عند نفاد حصة GitHub API يظل بالإمكان تنزيل رابط أصل عام دائم مع تحقق محلي.",
        "Кнопка + на панели вкладок открывает новый проект без остановки текущих загрузок. При исчерпании квоты GitHub API доступна прямая ссылка на публичный файл с локальной проверкой.",
      ),
    ],
    1: [
      t(
        "Switch between Sequential and Parallel modes. Multi-file transfers organize items into a collapsible folder tree with active files pinned at the top, and project tabs show live batch progress even while browsing other pages.",
        "بدّل بين الوضع المتتابع والمتوازي. تُرتَّب المهام متعددة الملفات داخل شجرة مجلدات قابلة للطي مع تثبيت الملفات النشطة بالأعلى، وتعرض تبويبات المشاريع نسبة التقدم المباشرة حتى أثناء تصفح الصفحات الأخرى.",
        "Переключайтесь между последовательным и параллельным режимами. Многофайловые задачи отображаются сворачиваемым деревом с закреплёнными активными файлами, а вкладки показывают прогресс в любом разделе.",
      ),
      t(
        "Sizes and speeds use unified binary units (B, KiB, MiB, GiB, TiB) with two decimal places above bytes. ETA uses a stabilized dual-EMA estimator that resets after pauses or disconnects.",
        "تُعرض الأحجام والسرعات بوحدات ثنائية موحدة (B وKiB وMiB وGiB وTiB) بمنزلتين عشريتين فوق البايت. يعتمد تقدير الوقت المتبقي على متوسط زمني رتيب مستقر يُعاد ضبطه عند التوقف أو الانقطاع.",
        "Размеры и скорости выводятся в двоичных единицах (B, KiB, MiB, GiB, TiB) с двумя знаками. Оценка времени сглажена и сбрасывается после пауз или обрывов.",
      ),
      t(
        "Completed cards record start time, finish time, total duration, active transfer duration and average speed while excluding reused or imported bytes from network speed. Right-click a project tab or sidebar item for quick actions.",
        "تسجّل البطاقات المكتملة وقت البدء والانتهاء والمدة الإجمالية وزمن النقل النشط ومتوسط السرعة مع استبعاد البايتات المعاد استخدامها أو المستوردة من السرعة الشبكية. انقر بزر الفأرة الأيمن على تبويب مشروع أو القائمة للوصول لإجراءات سريعة.",
        "Завершённые карточки сохраняют время старта и окончания, общую и активную длительность и среднюю скорость без учёта локально переиспользованных байт. Контекстное меню доступно на вкладках и панели.",
      ),
      t(
        "Pause individual jobs or the whole queue; keep partial files on disk for safe range resume. Use Recover interrupted downloads after restart. Removal lets you keep files (list only) or delete only app-owned files while protecting siblings and untracked files.",
        "أوقف مهمة واحدة أو الطابور كاملًا، واحتفظ بالأجزاء الجزئية على القرص لاستئناف آمن. استخدم «استعادة التنزيلات المنقطعة» بعد إعادة التشغيل. تتيح الإزالة إبقاء الملفات أو حذف ما يملكه التطبيق فقط مع حماية الملفات المجاورة وغير المتتبعة.",
        "Ставьте на паузу отдельные задачи или всю очередь и оставляйте частичные файлы для докачки. После перезапуска доступно восстановление. Удаление позволяет сохранить файлы либо удалить только принадлежащие приложению.",
      ),
    ],
    2: [
      t(
        "Library groups entries into one card per project with platform icon and localized type badge (Repository, Model, Dataset or Space), and asks you to select the intended root when multiple local copies exist.",
        "تجمع المكتبة السجلات في بطاقة واحدة لكل مشروع مع أيقونة المنصة وشارة النوع المحلية (مستودع أو نموذج أو بيانات أو مساحة)، وتطلب تحديد الجذر المقصود عند تعدد النسخ المحلية.",
        "Библиотека объединяет записи в одну карточку на проект со значком платформы и типом; при нескольких локальных копиях предлагается выбрать нужную папку.",
      ),
      t(
        "Use Update (Smart Repository Update) to classify files into 10 categories (matched, new, missing, corrupted, changed, modified, conflict, extra, removed, unverifiable) respecting all/rules/manual policies with 0 B transfer when everything matches. Verify performs a read-only check distinguishing publisher vs local hashes.",
        "استخدم «تحديث» (التحديث الذكي) لتصنيف الملفات إلى 10 فئات (مطابق، جديد، ناقص، تالف، متغير بعيدًا، معدّل محليًا، تعارض، محلي إضافي، محذوف من المصدر، غير قابل للتحقق) مع احترام سياسات الجميع/القواعد/اليدوي ونقل 0 B عند التطابق التام. يجري «تحقق» فحصًا للقراءة فقط يميّز بصمة الناشر عن المحلية.",
        "«Обновление» классифицирует файлы на 10 категорий с учётом режимов все/правила/вручную и 0 B загрузки при полном совпадении. «Проверка» только читает файлы и разделяет проверку по издателю и локальному хешу.",
      ),
      t(
        "Repair restores missing or corrupted files strictly within the pinned revision and offers a recovery backup before replacing locally modified files. Import / Link Folder connects a manually downloaded folder without claiming ownership of manual files, and Open Folder reveals the project root.",
        "يستعيد «إصلاح» الملفات الناقصة أو التالفة ضمن المراجعة المثبتة نفسها مع خيار حفظ نسخة استرداد قبل استبدال الملفات المعدّلة محليًا. يربط «استيراد / ربط مجلد» أي مجلد نُزّل يدويًا دون نسب ملكية ملفاته للتطبيق، ويفتح «فتح المجلد» جذر المشروع.",
        "«Восстановление» возвращает отсутствующие или повреждённые файлы в закреплённой ревизии с опцией резервной копии изменённых файлов. Привязка папки не присваивает ручные файлы приложению, а «Открыть папку» показывает корень проекта.",
      ),
      t(
        "Organize Existing Repository flattens redundant wrapper folders safely using a read-only streaming SHA-256 preview, staging rename for wrapper name collisions (such as models/), SQLite organize_journal crash recovery (resume or rollback), full post-move verification, atomic single-project DB update and zero re-downloaded bytes.",
        "يزيل «تنظيم مجلد مستودع قائم» طبقات التغليف الزائدة بأمان عبر معاينة SHA-256 متدفقة للقراءة فقط، وإعادة تسمية مرحلية عند تصادم اسم الغلاف مع مجلد داخلي (مثل models)، وسجل organize_journal في SQLite للاستئناف أو التراجع، وتحقق كامل بعد النقل، وتحديث ذري للمشروع المطابق وحده دون إعادة تنزيل أي بايت.",
        "«Организация папки репозитория» убирает лишнюю вложенность через предпросмотр SHA-256, временное переименование при совпадении имён (например models/), журнал отката organize_journal в SQLite, проверку после переноса и атомарное обновление записи без повторной загрузки.",
      ),
      t(
        "Smart Archive Update checks GitHub release folders (and supports a portable Windows shortcut). Audit library detects corrupted files or duplicate hashes without deleting them, Import / reindex restores manifests from disk, and cleanup actions leave files and history intact with Undo.",
        "يفحص «التحديث الذكي للأرشيف» مجلدات إصدارات GitHub (ويدعم اختصار Windows في النسخة المحمولة). يكشف فحص المكتبة الملفات التالفة أو المكررة دون حذفها، وتستعيد إعادة الفهرسة البيانات من القرص، كما تحفظ إزالة القائمة الملفات والسجل مع إمكانية التراجع.",
        "«Умное обновление архива» проверяет папки релизов GitHub (и создаёт ярлык в переносной версии). Аудит находит повреждения и дубликаты без удаления, переиндексация восстанавливает записи, а очистка списка поддерживает отмену.",
      ),
    ],
    3: [
      t(
        "Filter by All, GitHub or Hugging Face, search by repository, tag or path, and review post-download summaries or error messages for failed jobs.",
        "صفِّ حسب الكل أو GitHub أو Hugging Face، وابحث بالمستودع أو الوسم أو المسار، وراجع ملخصات ما بعد التنزيل أو أسباب فشل المهام.",
        "Фильтруйте по платформе, ищите по имени, тегу или пути и просматривайте итоги загрузок и сообщения об ошибках.",
      ),
      t(
        "Export visible history records to Archivist-history.json; exports include only safe metadata and never include credentials, tokens or job URLs.",
        "صدّر السجل الظاهر إلى ملف Archivist-history.json؛ يتضمن التصدير بيانات وصفية آمنة فقط ولا يشمل كلمات مرور أو رموزًا أو روابط المهام.",
        "Экспортируйте видимую историю в Archivist-history.json: выгружаются только безопасные метаданные без токенов, учётных данных и ссылок.",
      ),
      t(
        "Clean up selected rows, the current page or all history (except queued jobs) with confirmation and Undo. History cleanup is independent from Library and disk files.",
        "نظّف صفوفًا محددة أو الصفحة الحالية أو السجل كاملًا (باستثناء الطابور) بعد التأكيد مع إمكانية التراجع. يظل حذف السجل مستقلًا عن المكتبة وملفات القرص.",
        "Очищайте выбранные записи, страницу или всю историю (кроме очереди) с подтверждением и отменой. Очистка независима от библиотеки и файлов на диске.",
      ),
    ],
    4: [
      t(
        "Pick one of six download profiles, then narrow releases by date range, version bounds, newest stable, last N or manual selection. Configure architecture and file categories; regex overrides replace file rules.",
        "اختر أحد القوالب الستة، ثم حدّد نطاق الإصدارات بالتاريخ أو الرقم أو آخر مستقر أو عدد N أو اختيار يدوي. اضبط المعمارية وفئات الملفات؛ يستبدل التعبير المنتظم قواعد الملفات.",
        "Выберите один из шести профилей и ограничьте релизы по датам, версиям, последнему стабильному, числу N или вручную. Настройте архитектуру и типы файлов; регулярное выражение заменяет правила.",
      ),
      t(
        "Select Original, Title Case or Custom project naming and adjust the folder template (for example {ProjectName} v{Version}).",
        "اختر تسمية المشروع الأصلية أو Title Case أو اسمًا مخصصًا وعدّل قالب المجلد (مثل {ProjectName} v{Version}).",
        "Выберите исходное имя проекта, Title Case или своё название и шаблон папки (например {ProjectName} v{Version}).",
      ),
      t(
        "Name and save presets to reuse them across new downloads. Saving under an existing name updates that preset.",
        "سمِّ القالب واحفظه لإعادة استخدامه في التنزيلات الجديدة. الحفظ بنفس الاسم يحدّث القالب الحالي.",
        "Сохраняйте профили под именем для повторного использования; сохранение с тем же именем перезаписывает профиль.",
      ),
    ],
    5: [
      t(
        "Set the global Default Hugging Face folder layout (Project Folder, Owner / Project, Separate Revisions or Legacy Layout) for new downloads without altering existing or in-progress jobs.",
        "اضبط «سياسة مجلدات Hugging Face الافتراضية» (مجلد المشروع، المالك / المشروع، مجلد مستقل لكل مراجعة، أو التخطيط القديم) للتنزيلات الجديدة دون المساس بالمهام القائمة أو الجارية.",
        "Задайте глобальную структуру папок Hugging Face по умолчанию для новых задач, не меняя существующие или активные загрузки.",
      ),
      t(
        "Configure 1–6 simultaneous downloads, 1–6 connections per release, speed cap (0 removes the cap and enables parallel ranges for eligible large files), archive engines, low-resource compression, and periodic library/update check intervals.",
        "اضبط 1–6 تنزيلات متزامنة، و1–6 اتصالات لكل إصدار، وحد السرعة (0 يلغيه ويفعّل الأجزاء المتوازية للملفات الكبيرة المؤهلة)، ومحرك الضغط، ووضع توفير الموارد، وفترات الفحص الدوري.",
        "Настройте 1–6 параллельных загрузок, 1–6 соединений, лимит скорости (0 снимает лимит и включает многопоточную загрузку крупных файлов), архиватор, экономию ресурсов и интервалы проверок.",
      ),
      t(
        "Switch language (EN / AR / RU), light or dark mode and custom gradients from the title bar. Export or import settings and presets (Archivist-settings.json); imports preserve your destination, queue and accounts.",
        "بدّل اللغة (الإنجليزية/العربية/الروسية) والمظهر الداكن/الفاتح والتدرجات اللونية من شريط العنوان. صدّر أو استورد الإعدادات والقوالب (Archivist-settings.json) مع حفظ الوجهة والطابور والحسابات.",
        "Меняйте язык, тему и градиенты в заголовке окна. Экспортируйте и импортируйте настройки (Archivist-settings.json); папка назначения, очередь и аккаунты сохраняются.",
      ),
    ],
    6: [
      t(
        "Enter one repository or comma-separated Users & Organizations to inspect and archive multiple repositories sequentially into a folder outside the app.",
        "أدخل مستودعًا واحدًا أو أسماء مستخدمين ومؤسسات مفصولة بفاصلة إنجليزية لعرضها وأرشفتها بالتتابع داخل مجلد خارج التطبيق.",
        "Укажите один репозиторий или пользователей и организации через запятую, чтобы последовательно архивировать выбранные проекты.",
      ),
      t(
        "Full Git History uses Git for Windows (git clone --mirror / git fetch) to maintain Repository.git. Clone from the mirror locally to edit files; submodules and Git LFS require separate handling.",
        "يستخدم خيار «سجل Git بالكامل» أداة Git for Windows لإنشاء أو تحديث المرآة Repository.git. استنسخ المرآة محليًا للتحرير؛ تحتاج الوحدات الفرعية وGit LFS لمعالجة منفصلة.",
        "Полная история Git использует Git for Windows (Repository.git). Для редактирования клонируйте зеркало локально; подмодули и LFS обрабатываются отдельно.",
      ),
      t(
        "Source Snapshot downloads Source.zip or selective paths/globs with Git blob checks and source.json via the API. Offline Pages save local index.html, releases.html and pages.json.",
        "ينزّل «لقطة الكود المصدري» ملف Source.zip أو مسارات وأنماط انتقائية مع تحقق Git blob وحفظ source.json. تنشئ الصفحات دون اتصال ملفات index.html وreleases.html وpages.json محليًا.",
        "Снимок исходников загружает Source.zip или выбранные пути с проверкой Git blob и source.json. Локальные страницы сохраняют index.html, releases.html и pages.json.",
      ),
    ],
    16: [
      t(
        "Dedicated Hugging Face Watchlist located directly under the Hugging Face section in the left sidebar (separate from GitHub Watchlist). Analyze any model, dataset or Space in Hub Explorer and click Watch to track its branch or tag here.",
        "صفحة «متابعة Hugging Face» المستقلة الموجودة مباشرةً تحت قسم Hugging Face في البار الأيسر (منفصلة تمامًا عن متابعة GitHub). حلّل أي نموذج أو بيانات أو مساحة في مستكشف المنصة واضغط «متابعة» لإضافتها هنا.",
        "Отдельный раздел «Наблюдение Hugging Face» прямо под секцией Hugging Face в боковой панели (полностью отделён от наблюдения GitHub). Проанализируйте модель, датасет или Space в обзоре Hub и нажмите «Следить».",
      ),
      t(
        "Run manual checks (Check updates) or pick a periodic interval (15, 30, 60 or 180 minutes) while the app is open. Click Open on any entry to jump straight into Hub Explorer with that repository and revision loaded.",
        "شغّل الفحص يدويًا (فحص التحديثات) أو اختر فترة فحص دورية (15 أو 30 أو 60 أو 180 دقيقة) أثناء تشغيل التطبيق. انقر «فتح» بجوار أي عنصر للانتقال مباشرةً إلى مستكشف المنصة مع تحميل المستودع والمراجعة.",
        "Запускайте проверку вручную или по интервалу (15, 30, 60 или 180 мин.) при открытом приложении. Кнопка «Открыть» сразу загружает выбранный репозиторий в обзоре Hub.",
      ),
      t(
        "Enable Auto-update (safe only) per repository to opt in explicitly. Deduplication prevents repeated notifications or queued jobs for the same commit SHA; conflicts, local edits or uncertain changes always trigger Review required instead of overwriting files.",
        "فعّل «تحديث تلقائي (آمن فقط)» بشكل صريح لكل مستودع عند الرغبة. يمنع نظام عدم التكرار تكرار الإشعارات أو المهام لنفس معرّف SHA، بينما تعرض التعارضات والتعديلات المحلية حالة «يتطلب مراجعة» دون الكتابة فوق ملفاتك.",
        "При необходимости включите безопасное автообновление для конкретного репозитория. Защита от дубликатов исключает повторные уведомления и задачи для того же SHA, а конфликты и локальные правки помечаются как требующие проверки.",
      ),
    ],
    7: [
      t(
        "Dedicated GitHub Watchlist under the GitHub section in the left sidebar. Track GitHub releases and public HTTPS websites (ETag or Last-Modified required, optional regex filter, 2 GiB cap, SHA-256 verification and single-file extraction from Zip or tar.gz). Note: Hugging Face models, datasets and Spaces are tracked in their own Watchlist under Hugging Face.",
        "صفحة «متابعة GitHub» المستقلة تحت قسم GitHub في البار الأيسر. تتابع إصدارات GitHub والمواقع العامة عبر HTTPS (يتطلب ETag أو Last-Modified مع مرشّح اختياري وحد 2 GiB وتحقق SHA-256 واستخراج ملف واحد من Zip أو tar.gz). ملاحظة: تُتابَع نماذج وبيانات ومساحات Hugging Face في صفحة متابعة مستقلة تحت قسم Hugging Face.",
        "Отдельный раздел «Наблюдение GitHub» под секцией GitHub в боковой панели. Отслеживает релизы GitHub и публичные HTTPS-сайты (ETag/Last-Modified, фильтр, лимит 2 GiB, SHA-256 и извлечение одного файла из Zip/tar.gz). Модели, датасеты и Spaces Hugging Face отслеживаются в отдельном разделе под Hugging Face.",
      ),
      t(
        "Run manual checks or daily, weekly or monthly schedules while the app is open (missed checks catch up on launch). Notifications are separated from opt-in per-project automatic downloads.",
        "شغّل الفحص يدويًا أو وفق جدول يومي أو أسبوعي أو شهري أثناء تشغيل التطبيق (تُستدرك المواعيد الفائتة عند الفتح). تُفصل الإشعارات عن التنزيل التلقائي الاختياري لكل مشروع.",
        "Запускайте проверки вручную или по расписанию при открытом приложении (пропущенные выполняются при запуске). Уведомления отделены от добровольной автозагрузки.",
      ),
      t(
        "Compare commits between releases, mark favorites, ignore specific tags, review retention deletions before permanent removal and export watchlist status to CSV.",
        "قارن التعديلات (Commits) بين الإصدارات، وحدّد المفضلة، وتجاهل وسومًا محددة، وراجع الحذف وفق سياسة الاحتفاظ قبل الإزالة النهائية، وصدّر حالة المتابعة إلى CSV.",
        "Сравнивайте коммиты между релизами, отмечайте избранное, пропускайте теги, проверяйте удаления по политике хранения и экспортируйте статус в CSV.",
      ),
    ],
    8: [
      t(
        "Hugging Face accounts stay strictly isolated from GitHub. Add a read token for gated repositories either for the current session only or remembered in SQLite (hub_accounts) protected with Windows DPAPI.",
        "تبقى حسابات Hugging Face معزولةً تمامًا عن GitHub. أضف رمز قراءة للمستودعات المقيدة للجلسة الحالية فقط أو محفوظًا في جدول hub_accounts المحمي بـ Windows DPAPI.",
        "Аккаунты Hugging Face полностью изолированы от GitHub. Токен чтения можно сохранить только на сессию или в SQLite (hub_accounts) под защитой Windows DPAPI.",
      ),
      t(
        "For GitHub, use a fine-grained read token or OAuth Device Flow (enter the code only at github.com/login/device). Advanced OAuth ID settings are for forks; the repo scope grants write access.",
        "في GitHub استخدم رمز وصول محدود الصلاحيات أو تسجيل الدخول عبر OAuth Device Flow (أدخل الرمز في github.com/login/device فقط). إعدادات المعرّف المتقدمة مخصصة للنسخ المتفرعة، وصلاحية repo تمنح حق الكتابة.",
        "Для GitHub доступны токены с ограниченными правами и OAuth Device Flow (вводите код только на github.com/login/device). Поле своего ID нужно лишь для форков; область repo даёт право записи.",
      ),
      t(
        "Eligible GitHub OAuth sessions renew automatically using DPAPI-protected storage and Windows Credential Manager. Check quota and reset timers, switch accounts for new requests, and revoke tokens remotely on the platform when needed.",
        "تتجدد جلسات GitHub OAuth المؤهلة تلقائيًا باستخدام حماية DPAPI ومدير بيانات اعتماد Windows. راجع الحصة وموعد التجدد، وبدّل الحساب للطلبات الجديدة، وألغِ الرمز من موقع المنصة نفسها عند الحاجة.",
        "Поддерживаемые сеансы GitHub OAuth продлеваются автоматически с защитой DPAPI и диспетчера учётных данных Windows. Контролируйте квоту и отзывайте токены на сайте платформы отдельно.",
      ),
    ],
    9: [
      t(
        "Requires GitHub CLI (gh.exe) installed in its standard location. The selected app account takes precedence over the environment token and local gh session.",
        "يتطلب تثبيت GitHub CLI (gh.exe) في مساره المعتاد. يتقدّم الحساب المحدد داخل التطبيق على رمز البيئة ثم جلسة gh المحلية.",
        "Требуется установленный GitHub CLI (gh.exe) в стандартной папке. Выбранный аккаунт имеет приоритет перед токеном среды и локальной сессией gh.",
      ),
      t(
        "Browse branches, issues, pull requests, Actions runs and installed extensions, or send read-only API queries. Review generated automation commands before running them in PowerShell.",
        "استعرض الفروع والمشكلات وطلبات الدمج وتشغيلات Actions والإضافات المثبتة، أو نفّذ استعلامات API للقراءة فقط. راجع أوامر الأتمتة قبل تشغيلها في PowerShell.",
        "Просматривайте ветки, задачи, запросы на слияние, запуски Actions и расширения или выполняйте запросы чтения API. Проверяйте команды перед запуском в PowerShell.",
      ),
      t(
        "Remote write actions (create branch/issue/PR, change state, rerun or cancel Actions) modify GitHub directly and require a single-use confirmation valid for two minutes.",
        "عمليات الكتابة البعيدة (إنشاء فرع أو مشكلة أو طلب دمج، تغيير الحالة، إعادة تشغيل أو إلغاء Actions) تعدّل GitHub مباشرةً وتتطلب تأكيدًا لمرة واحدة صالحًا لدقيقتين.",
        "Операции записи (ветки, задачи, PR, повтор/отмена Actions) изменяют GitHub напрямую и требуют одноразового подтверждения в течение двух минут.",
      ),
    ],
    10: [
      t(
        "Filter analytics by provider, project and time range (7, 30 or 90 days, or all time). Metrics use the visible history and local start date.",
        "صفِّ التحليلات حسب المنصة والمشروع والفترة (7 أو 30 أو 90 يومًا أو كل الفترات). تعتمد الأرقام على السجل الظاهر وتاريخ البدء المحلي.",
        "Фильтруйте аналитику по платформе, проекту и периоду (7, 30, 90 дней или всё время). Учитывается видимая история и местная дата старта.",
      ),
      t(
        "Switch the activity chart between binary transfer volume and completed jobs. Hover or focus bars with the keyboard for exact totals; sizes reflect completed files before compression.",
        "بدّل مخطط النشاط بين الحجم الثنائي والعمليات المكتملة. مرّر المؤشر أو استخدم لوحة المفاتيح على الأعمدة لعرض التفاصيل؛ تعكس الأحجام الملفات المكتملة قبل الضغط.",
        "Переключайте график между объёмом и завершёнными задачами. Подсказки доступны мышью и с клавиатуры; объём считается до сжатия.",
      ),
      t(
        "Use the status ring to distinguish failures, cancellations and unfinished jobs. Sort table columns or click a project name to filter the dashboard.",
        "استخدم حلقة الحالات للتمييز بين الفشل والإلغاء والعمليات غير المكتملة. رتّب أعمدة الجدول أو انقر اسم المشروع لتصفية اللوحة كلها.",
        "Кольцо статусов различает ошибки, отмены и незавершённые задачи. Сортируйте столбцы или нажмите имя проекта для фильтрации панели.",
      ),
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
    { title: t("Workspace", "مساحة العمل", "Рабочая область"), ids: [0, 1, 2, 3, 10, 13, 14] },
    { title: "GitHub", ids: [6, 7, 9] },
    { title: "Hugging Face", ids: [12, 16] },
    { title: t("Preferences", "التفضيلات", "Параметры"), ids: [4, 5, 8, 15] },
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
