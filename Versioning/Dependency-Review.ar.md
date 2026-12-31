# خطة مراجعة الاعتماديات في 31 ديسمبر 2026

## نتيجة التنفيذ في 31 ديسمبر 2026

شملت المراجعة 226 بندًا. تحقق الهدف في جميع المسارات لـ57 بندًا، وخرج 83 بندًا من شجرة الاعتماديات، وتعايش الإصدار المستهدف أو الأحدث مع إصدار أقدم في 25 بندًا. تحقق تحديث جزئي واحد وبقي 60 بندًا دون بلوغ الهدف بسبب قيود المكتبات الأم. تم بلوغ أهداف الاعتماديات المباشرة وأدوات التطوير الـ22.

هذه مقارنة لملفّي القفل بعد حل التحديثات. تُقرأ الأهداف والقرارات الأصلية أسفل التقرير كسجل للخطة قبل التنفيذ. لم تتغير نسخة البرنامج أو ملفات المستخدم.

شمل التحديث جميع الاعتماديات المباشرة وأدوات التطوير الواردة في الخطة. في Windows توجد نسخ أخرى من windows-sys لمستهلكين مختلفين، ويستخدم التطبيق مباشرة 0.101.0. خرجت بعض الحزم نهائيًا بعد تحديث المكتبات الأم. يشير «تعايش إصدارات» إلى توفر الهدف في مسار مع بقاء إصدارات أخرى في مسارات مختلفة. «قيد انتقالي» يعني أن حل الاعتماديات لم يصل إلى الهدف أو أن الحزمة تأتي مضمّنة مع مكتبة أخرى. لا يُعدّ حذف حزمة انتقالية ترقية لها.

- فُحصت الإصدارات المحلولة وعددها 640 عبر OSV ولم يظهر تطابق وقت الفحص. لا يضمن ذلك غياب العيوب. حدّثت النواة rusqlite إلى 0.44.0 وlibsqlite3-sys إلى 0.41.0. أصبحت نسخة SQLite المضمّنة 3.55.0، وتجاوزت حد الإصلاح في [تنبيه RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0459.html).
- تعرض خانة القيود أمثلة من إعلانات المكتبات الأم، بما فيها الاعتماديات الخاصة بالمنصات الاختيارية. مرجع الحسم هو [Cargo.lock](Manifests/Cargo.lock) و[package-lock.json](Manifests/package-lock.json). لم تُفرض إصدارات لا تقبلها المكتبات الأم.
- لإعادة التقييم، راجع إصدارات المكتبة الأم أولًا ثم أعد حل القفل والاختبارات. لا تتطلب هذه المراجعة إنشاء نسخة محمولة.

| الحزمة | السابق | الهدف | الإصدارات المحلولة | النتيجة | أمثلة لقيود الأم |
| --- | --- | --- | --- | --- | --- |
| libsqlite3-sys | 0.30.1 | 0.41.0 | 0.41.0 | محدّثة | — |
| rusqlite | 0.32.1 | 0.44.0 | 0.44.0 | محدّثة | — |
| serde_json | 1.0.157 | 1.0.158 | 1.0.158 | محدّثة | — |
| tokio | 1.55.0 | 1.55.1 | 1.55.1 | محدّثة | — |
| uuid | 1.30.0 | 1.30.1 | 1.30.1 | محدّثة | — |
| @radix-ui/react-slot | 1.5.4 | 1.5.6 | 1.5.6 | محدّثة | — |
| zustand | 5.1.0 | 5.1.1 | 5.1.1 | محدّثة | — |
| flate2 | 1.1.11 | 1.2.0 | 1.2.0 | محدّثة | — |
| @tanstack/react-query | 5.108.9 | 5.109.0 | 5.109.0 | محدّثة | — |
| lzma-rust2 | 0.19.0 | 0.27.0 | 0.27.0 | محدّثة | — |
| reqwest | 0.12.28 | 0.13.6 | 0.13.6 | محدّثة | — |
| sevenz-rust2 | 0.21.6 | 0.30.0 | 0.30.0 | محدّثة | — |
| sha1 | 0.10.7 | 0.11.0 | 0.11.0 | محدّثة | — |
| sha2 | 0.10.9 | 0.11.3 | 0.11.3 | محدّثة | — |
| windows-sys | 0.61.2 | 0.101.0 | 0.45.0, 0.52.0, 0.61.2, 0.101.0 | تعايش إصدارات | dbus ^0.61.0، dirs-sys >=0.59.0، errno >=0.52, <0.62، gio-sys >=0.52, <=0.61 |
| @tanstack/react-table | 8.21.3 | 9.3.8 | 9.3.8 | محدّثة | — |
| @vitejs/plugin-react | 4.7.0 | 6.4.0 | 6.4.0 | محدّثة | — |
| i18next | 26.3.4 | 27.2.17 | 27.2.17 | محدّثة | — |
| lucide-react | 0.468.0 | 1.97.0 | 1.97.0 | محدّثة | — |
| motion | 12.43.0 | 15.0.4 | 15.0.4 | محدّثة | — |
| react-i18next | 15.7.4 | 18.0.5 | 18.0.5 | محدّثة | — |
| typescript | 5.9.3 | 7.1.2 | 7.1.2 | محدّثة | — |
| vite | 6.4.6 | 8.4.6 | 8.4.6 | محدّثة | — |
| base64 | 0.21.7 | 0.23.1 | 0.21.7, 0.23.1 | تعايش إصدارات | hyper-util ^0.23، plist ^0.23.1، reqwest ^0.23، swift-rs ^0.21.0 |
| base64 | 0.22.1 | 0.23.1 | 0.21.7, 0.23.1 | تعايش إصدارات | hyper-util ^0.23، plist ^0.23.1، reqwest ^0.23، swift-rs ^0.21.0 |
| bitflags | 2.13.2 | 2.13.4 | 2.13.4 | محدّثة | — |
| block-buffer | 0.10.4 | 0.12.3 | 0.12.3 | محدّثة | — |
| cc | 1.15.0 | 1.16.0 | 1.16.0 | محدّثة | — |
| cfb | 0.14.0 | 0.17.0 | 0.14.0 | قيد انتقالي | infer ^0.14 |
| cpufeatures | 0.2.17 | 0.3.2 | 0.3.2 | محدّثة | — |
| crypto-common | 0.1.7 | 0.2.2 | 0.2.2 | محدّثة | — |
| digest | 0.10.7 | 0.11.3 | 0.11.3 | محدّثة | — |
| dlopen2 | 0.8.2 | 0.9.0 | 0.8.2 | قيد انتقالي | tao ^0.8.0 |
| dlopen2_derive | 0.4.3 | 0.5.0 | 0.4.3 | قيد انتقالي | dlopen2 ^0.4 |
| dtoa-short | 0.3.5 | 0.4.0 | 0.3.5 | قيد انتقالي | cssparser ^0.3 |
| field-offset | 0.3.7 | 0.3.8 | 0.3.8 | محدّثة | — |
| foreign-types | 0.3.2 | 0.5.0 | 0.3.2 | قيد انتقالي | openssl ^0.3.1 |
| foreign-types-shared | 0.1.1 | 0.3.1 | 0.1.1 | قيد انتقالي | foreign-types ^0.1 |
| generic-array | 0.14.7 | 1.4.5 | — | خرجت من الشجرة | — |
| getrandom | 0.2.17 | 0.4.4 | 0.2.17, 0.3.4, 0.4.4 | تعايش إصدارات | ring ^0.2.10، tauri ^0.3، tempfile >=0.3.0, <0.5، uuid ^0.4 |
| getrandom | 0.3.4 | 0.4.4 | 0.2.17, 0.3.4, 0.4.4 | تعايش إصدارات | ring ^0.2.10، tauri ^0.3، tempfile >=0.3.0, <0.5، uuid ^0.4 |
| hashbrown | 0.12.3 | 0.17.2 | 0.12.3, 0.17.2 | تعايش إصدارات | hashlink ^0.17، indexmap ^0.12، indexmap ^0.17 |
| hashbrown | 0.14.5 | 0.17.2 | 0.12.3, 0.17.2 | تعايش إصدارات | hashlink ^0.17، indexmap ^0.12، indexmap ^0.17 |
| hashlink | 0.9.1 | 0.12.3 | 0.12.3 | محدّثة | — |
| hyper-util | 0.1.22 | 0.1.23 | 0.1.23 | محدّثة | — |
| indexmap | 1.9.3 | 2.15.0 | 1.9.3, 2.15.0 | تعايش إصدارات | plist ^2.14.0، schemars ^1.2، schemars ^2.0، toml ^2.13.0 |
| jni | 0.21.1 | 0.22.5 | 0.21.1, 0.22.5 | تعايش إصدارات | rustls-platform-verifier ^0.22، rustls-platform-verifier ^0.22.4، tao ^0.21، tauri ^0.21 |
| jni-sys | 0.3.1 | 0.4.1 | 0.3.1, 0.4.1 | تعايش إصدارات | jni ^0.3.0، jni ^0.4.1، jni-sys ^0.4، ndk ^0.3 |
| js-sys | 0.3.107 | 0.3.108 | 0.3.109 | محدّثة | — |
| json-patch | 5.0.0 | 6.0.0 | 5.0.0 | قيد انتقالي | tauri-build ^5، tauri-codegen ^5، tauri-utils ^5.0 |
| libredox | 0.1.25 | 0.2.3 | 0.1.25 | قيد انتقالي | redox_users ^0.1.3 |
| lock_api | 0.4.14 | 0.5.0 | 0.4.14 | قيد انتقالي | parking_lot ^0.4.14 |
| miniz_oxide | 0.8.9 | 0.9.1 | 0.8.9, 0.9.1 | تعايش إصدارات | flate2 ^0.9.0، png ^0.8 |
| num_enum | 0.7.6 | 0.7.7 | 0.7.7 | محدّثة | — |
| num_enum_derive | 0.7.6 | 0.7.7 | 0.7.7 | محدّثة | — |
| parking_lot | 0.12.5 | 0.13.0 | 0.12.5 | قيد انتقالي | string_cache ^0.12، tao ^0.12 |
| parking_lot_core | 0.9.12 | 0.10.0 | 0.9.12 | قيد انتقالي | parking_lot ^0.9.12 |
| plist | 1.11.0 | 1.11.1 | 1.11.1 | محدّثة | — |
| proc-macro2 | 1.0.107 | 1.0.113 | 1.0.113 | محدّثة | — |
| quick-xml | 0.42.0 | 0.43.0 | 0.43.0 | محدّثة | — |
| r-efi | 5.3.0 | 7.2.0 | 5.3.0, 7.2.0 | تعايش إصدارات | getrandom ^5.1، getrandom ^7 |
| redox_syscall | 0.5.18 | 0.10.0 | 0.5.18 | قيد انتقالي | parking_lot_core ^0.5 |
| reqwest | 0.13.5 | 0.13.6 | 0.13.6 | محدّثة | — |
| schemars | 0.8.22 | 1.2.3 | 0.8.22 | قيد انتقالي | tauri-plugin ^0.8.22، tauri-plugin-fs ^0.8، tauri-utils ^0.8.22 |
| schemars_derive | 0.8.22 | 1.2.3 | 0.8.22 | قيد انتقالي | schemars =0.8.22 |
| selectors | 0.41.0 | 0.44.0 | 0.41.0 | قيد انتقالي | dom_query ^0.41.0 |
| serde_derive_internals | 0.29.1 | 0.30.0 | 0.29.1 | قيد انتقالي | schemars_derive ^0.29 |
| servo_arc | 0.5.0 | 0.7.0 | 0.5.0 | قيد انتقالي | selectors ^0.5.0 |
| smallvec | 1.16.7 | 2.0.0 | 1.16.7 | قيد انتقالي | cfg-expr ^1.15، cssparser ^1.0، gio ^1، glib ^1.15 |
| syn | 2.0.119 | 3.0.14 | 2.0.119, 3.0.14 | تعايش إصدارات | cssparser-macros >=2, <4، darling_core ^3.0.0، darling_macro ^3.0.0، derive_more-impl ^2.0.45 |
| syn | 3.0.10 | 3.0.14 | 2.0.119, 3.0.14 | تعايش إصدارات | cssparser-macros >=2, <4، darling_core ^3.0.0، darling_macro ^3.0.0، derive_more-impl ^2.0.45 |
| system-deps | 7.0.8 | 10.0.0 | 7.0.8, 9.0.1 | قيد انتقالي | atk-sys ^9، cairo-sys-rs ^9، gdk-pixbuf-sys ^9، gdk-sys ^9 |
| system-deps | 9.0.1 | 10.0.0 | 7.0.8, 9.0.1 | قيد انتقالي | atk-sys ^9، cairo-sys-rs ^9، gdk-pixbuf-sys ^9، gdk-sys ^9 |
| tao | 0.38.0 | 0.38.1 | 0.38.1 | محدّثة | — |
| target-lexicon | 0.13.5 | 0.13.6 | 0.13.5 | قيد انتقالي | cfg-expr =0.13.5 |
| thiserror | 1.0.69 | 2.0.28 | 1.0.69, 2.0.28 | تعايش إصدارات | cargo_metadata ^2.0.12، jni ^1.0.20، jni ^2، json-patch ^2 |
| thiserror | 2.0.24 | 2.0.28 | 1.0.69, 2.0.28 | تعايش إصدارات | cargo_metadata ^2.0.12، jni ^1.0.20، jni ^2، json-patch ^2 |
| thiserror-impl | 1.0.69 | 2.0.28 | 1.0.69, 2.0.28 | تعايش إصدارات | thiserror =1.0.69، thiserror =2.0.28 |
| thiserror-impl | 2.0.24 | 2.0.28 | 1.0.69, 2.0.28 | تعايش إصدارات | thiserror =1.0.69، thiserror =2.0.28 |
| tower-http | 0.6.11 | 0.7.1 | 0.7.1 | محدّثة | — |
| tray-icon | 0.27.0 | 0.29.0 | 0.27.0 | قيد انتقالي | tauri ^0.27 |
| walkdir | 2.5.1 | 3.1.1 | 2.5.1 | قيد انتقالي | jni ^2، tauri-build ^2، tauri-codegen ^2، tauri-plugin ^2 |
| wasi | 0.11.1+wasi-snapshot-preview1 | 0.14.7+wasi-0.2.4 | 0.11.1+wasi-snapshot-preview1 | قيد انتقالي | getrandom ^0.11، mio ^0.11.0 |
| wasip2 | 1.0.4+wasi-0.2.12 | 2.0.2+wasi-0.2.12 | 1.0.4+wasi-0.2.12 | قيد انتقالي | getrandom ^1 |
| wasm-bindgen | 0.2.130 | 0.2.131 | 0.2.132 | محدّثة | — |
| wasm-bindgen-futures | 0.4.80 | 0.4.81 | 0.4.82 | محدّثة | — |
| wasm-bindgen-macro | 0.2.130 | 0.2.131 | 0.2.132 | محدّثة | — |
| wasm-bindgen-macro-support | 0.2.130 | 0.2.131 | 0.2.132 | محدّثة | — |
| wasm-bindgen-shared | 0.2.130 | 0.2.131 | 0.2.132 | محدّثة | — |
| wasm-streams | 0.4.2 | 0.7.1 | 0.5.0 | تحديث جزئي | reqwest ^0.5 |
| wasm-streams | 0.5.0 | 0.7.1 | 0.5.0 | قيد انتقالي | reqwest ^0.5 |
| web-sys | 0.3.107 | 0.3.108 | 0.3.109 | محدّثة | — |
| window-vibrancy | 0.8.1 | 0.9.0 | 0.8.1 | قيد انتقالي | tauri ^0.8.1 |
| windows | 0.62.2 | 0.101.0 | 0.62.2 | قيد انتقالي | tao ^0.62، tauri ^0.62، tauri-runtime ^0.62، tauri-runtime-wry ^0.62 |
| windows-collections | 0.3.2 | 0.101.0 | 0.3.2 | قيد انتقالي | windows ^0.3.2 |
| windows-core | 0.62.2 | 0.101.0 | 0.62.2 | قيد انتقالي | tao ^0.62، webview2-com ^0.62، webview2-com-sys ^0.62، windows ^0.62.2 |
| windows-future | 0.3.2 | 0.101.0 | 0.3.2 | قيد انتقالي | windows ^0.3.2 |
| windows-implement | 0.60.2 | 0.101.0 | 0.60.2 | قيد انتقالي | windows-core ^0.60.2 |
| windows-interface | 0.59.3 | 0.101.0 | 0.59.3 | قيد انتقالي | windows-core ^0.59.3 |
| windows-link | 0.100.0 | 0.101.0 | 0.2.1, 0.100.0, 0.101.0 | تعايش إصدارات | jni ^0.100، libloading ^0.2، parking_lot_core ^0.2.0، tokio ^0.101 |
| windows-link | 0.2.1 | 0.101.0 | 0.2.1, 0.100.0, 0.101.0 | تعايش إصدارات | jni ^0.100، libloading ^0.2، parking_lot_core ^0.2.0، tokio ^0.101 |
| windows-numerics | 0.3.1 | 0.101.0 | 0.3.1 | قيد انتقالي | windows ^0.3.1 |
| windows-result | 0.4.1 | 0.101.0 | 0.4.1, 0.101.0 | تعايش إصدارات | windows-core ^0.4.1، windows-registry ^0.101.0 |
| windows-strings | 0.5.1 | 0.101.0 | 0.5.1, 0.101.0 | تعايش إصدارات | windows-core ^0.5.1، windows-registry ^0.101.0 |
| windows-sys | 0.45.0 | 0.101.0 | 0.45.0, 0.52.0, 0.61.2, 0.101.0 | تعايش إصدارات | dbus ^0.61.0، dirs-sys >=0.59.0، errno >=0.52, <0.62، gio-sys >=0.52, <=0.61 |
| windows-sys | 0.52.0 | 0.101.0 | 0.45.0, 0.52.0, 0.61.2, 0.101.0 | تعايش إصدارات | dbus ^0.61.0، dirs-sys >=0.59.0، errno >=0.52, <0.62، gio-sys >=0.52, <=0.61 |
| windows-targets | 0.42.2 | 0.53.5 | 0.42.2, 0.52.6 | قيد انتقالي | windows-sys ^0.42.1، windows-sys ^0.52.0 |
| windows-targets | 0.52.6 | 0.53.5 | 0.42.2, 0.52.6 | قيد انتقالي | windows-sys ^0.42.1، windows-sys ^0.52.0 |
| windows-threading | 0.2.1 | 0.101.0 | 0.2.1 | قيد انتقالي | windows-future ^0.2.1 |
| windows-version | 0.1.7 | 0.101.0 | 0.1.7 | قيد انتقالي | tao ^0.1، window-vibrancy ^0.1، wry ^0.1 |
| windows_aarch64_gnullvm | 0.42.2 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_aarch64_gnullvm | 0.52.6 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_aarch64_msvc | 0.42.2 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_aarch64_msvc | 0.52.6 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_i686_gnu | 0.42.2 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_i686_gnu | 0.52.6 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_i686_gnullvm | 0.52.6 | 0.53.1 | 0.52.6 | قيد انتقالي | windows-targets ^0.52.6 |
| windows_i686_msvc | 0.42.2 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_i686_msvc | 0.52.6 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_x86_64_gnu | 0.42.2 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_x86_64_gnu | 0.52.6 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_x86_64_gnullvm | 0.42.2 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_x86_64_gnullvm | 0.52.6 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_x86_64_msvc | 0.42.2 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| windows_x86_64_msvc | 0.52.6 | 0.53.1 | 0.42.2, 0.52.6 | قيد انتقالي | windows-targets ^0.42.2، windows-targets ^0.52.6 |
| wit-bindgen | 0.57.1 | 0.64.1 | 0.57.1 | قيد انتقالي | wasip2 ^0.57.1 |
| wry | 0.58.2 | 0.58.3 | 0.58.3 | محدّثة | — |
| @babel/code-frame | 7.29.20 | 8.1.8 | — | خرجت من الشجرة | — |
| @babel/compat-data | 7.29.17 | 8.1.7 | — | خرجت من الشجرة | — |
| @babel/core | 7.29.21 | 8.1.9 | — | خرجت من الشجرة | — |
| @babel/generator | 7.29.21 | 8.1.9 | — | خرجت من الشجرة | — |
| @babel/helper-compilation-targets | 7.29.17 | 8.1.5 | — | خرجت من الشجرة | — |
| @babel/helper-globals | 7.29.17 | 8.1.7 | — | خرجت من الشجرة | — |
| @babel/helper-module-imports | 7.29.17 | 8.1.5 | — | خرجت من الشجرة | — |
| @babel/helper-module-transforms | 7.29.20 | 8.1.8 | — | خرجت من الشجرة | — |
| @babel/helper-plugin-utils | 7.29.17 | 8.1.5 | — | خرجت من الشجرة | — |
| @babel/helper-string-parser | 7.29.20 | 8.1.8 | — | خرجت من الشجرة | — |
| @babel/helper-validator-identifier | 7.29.20 | 8.1.8 | — | خرجت من الشجرة | — |
| @babel/helper-validator-option | 7.29.17 | 8.1.5 | — | خرجت من الشجرة | — |
| @babel/helpers | 7.29.20 | 8.1.8 | — | خرجت من الشجرة | — |
| @babel/parser | 7.29.21 | 8.1.9 | — | خرجت من الشجرة | — |
| @babel/runtime | 7.29.20 | 8.1.8 | — | خرجت من الشجرة | — |
| @babel/template | 7.29.17 | 8.1.5 | — | خرجت من الشجرة | — |
| @babel/traverse | 7.29.20 | 8.1.8 | — | خرجت من الشجرة | — |
| @babel/types | 7.29.20 | 8.1.8 | — | خرجت من الشجرة | — |
| @emnapi/wasi-threads | 1.2.3 | 2.3.1 | 1.2.3 | قيد انتقالي | @emnapi/core 1.2.3، @tailwindcss/oxide-wasm32-wasi ^1.2.3 |
| @esbuild/aix-ppc64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/android-arm | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/android-arm64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/android-x64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/darwin-arm64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/darwin-x64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/freebsd-arm64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/freebsd-x64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-arm | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-arm64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-ia32 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-loong64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-mips64el | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-ppc64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-riscv64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-s390x | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/linux-x64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/netbsd-arm64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/netbsd-x64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/openbsd-arm64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/openbsd-x64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/openharmony-arm64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/sunos-x64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/win32-arm64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/win32-ia32 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @esbuild/win32-x64 | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| @napi-rs/wasm-runtime | 1.2.2 | 1.3.1 | 1.2.2 | قيد انتقالي | @tailwindcss/oxide-wasm32-wasi ^1.2.2 |
| @radix-ui/utils | 0.0.6 | 0.0.8 | 0.0.8 | محدّثة | — |
| @rolldown/pluginutils | 1.0.0-beta.27 | 1.1.2 | 1.1.2 | محدّثة | — |
| @rollup/rollup-android-arm-eabi | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-android-arm64 | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-android-x64 | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-darwin-arm64 | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-darwin-x64 | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-freebsd-arm64 | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-freebsd-x64 | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-arm-gnueabihf | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-arm-musleabihf | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-arm64-gnu | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-arm64-musl | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-loong64-gnu | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-loong64-musl | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-ppc64-gnu | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-ppc64-musl | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-riscv64-gnu | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-riscv64-musl | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-s390x-gnu | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-x64-gnu | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-linux-x64-musl | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-openbsd-x64 | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-openharmony-arm64 | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-win32-arm64-msvc | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-win32-ia32-msvc | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-win32-x64-gnu | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @rollup/rollup-win32-x64-msvc | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| @tanstack/query-core | 5.108.9 | 5.109.0 | 5.109.0 | محدّثة | — |
| @tanstack/table-core | 8.21.3 | 9.3.8 | 9.3.8 | محدّثة | — |
| @tybys/wasm-util | 0.10.3 | 0.11.3 | 0.10.3 | قيد انتقالي | @napi-rs/wasm-runtime ^0.10.3، @tailwindcss/oxide-wasm32-wasi ^0.10.3 |
| baseline-browser-mapping | 2.11.45 | 2.11.46 | — | خرجت من الشجرة | — |
| browserslist | 4.29.6 | 4.30.0 | — | خرجت من الشجرة | — |
| electron-to-chromium | 1.5.513 | 1.5.517 | — | خرجت من الشجرة | — |
| esbuild | 0.25.12 | 0.28.2 | — | خرجت من الشجرة | — |
| framer-motion | 12.43.0 | 15.0.4 | 15.0.4 | محدّثة | — |
| html-parse-stringify | 3.1.0 | 4.0.1 | 4.0.1 | محدّثة | — |
| js-tokens | 4.0.0 | 10.0.3 | — | خرجت من الشجرة | — |
| lru-cache | 5.1.1 | 11.6.8 | — | خرجت من الشجرة | — |
| magic-string | 1.5.1 | 1.5.4 | 1.5.4 | محدّثة | — |
| motion-dom | 12.43.0 | 15.0.4 | 15.0.4 | محدّثة | — |
| motion-utils | 12.39.0 | 15.0.4 | 15.0.4 | محدّثة | — |
| nanoid | 3.3.20 | 6.0.2 | 3.3.20 | قيد انتقالي | postcss ^3.3.20 |
| node-releases | 2.0.70 | 2.0.71 | — | خرجت من الشجرة | — |
| react-redux | 9.3.2 | 9.3.3 | 9.3.3 | محدّثة | — |
| react-refresh | 0.17.0 | 0.19.0 | — | خرجت من الشجرة | — |
| reselect | 5.2.0 | 5.4.0 | 5.2.0, 5.4.0 | تعايش إصدارات | @reduxjs/toolkit ^5.4.0، recharts 5.2.0 |
| rollup | 4.71.1 | 5.2.1 | — | خرجت من الشجرة | — |
| semver | 6.3.2 | 7.8.6 | — | خرجت من الشجرة | — |
| tslib | 2.8.1 | 2.9.1 | 2.8.1 | قيد انتقالي | @emnapi/core ^2.4.0، @emnapi/runtime ^2.4.0، @emnapi/wasi-threads ^2.4.0، @tailwindcss/oxide-wasm32-wasi ^2.8.1 |
| undici-types | 8.9.0 | 8.14.1 | 8.9.0 | قيد انتقالي | @types/node ~8.9.0 |
| update-browserslist-db | 1.4.0 | 1.4.1 | — | خرجت من الشجرة | — |
| yallist | 3.1.1 | 5.0.0 | — | خرجت من الشجرة | — |

## الخطة الأصلية قبل التحديث

فُحص 714 إدخالًا في ملفّي القفل عبر سجلي npm وCargo، وطوبقت الإصدارات المثبتة مع [OSV](https://osv.dev/). يضم الجدول 226 ترقية محتملة بعد استبعاد بيانات البناء من مقارنة الإصدارات. قد تتكرر الحزمة لإصدارات أو منصات مختلفة. أحدث إصدار مرشح للمراجعة، وقد تمنع قيود الحزمة الأم تثبيته. لم يُغيّر الفحص أي اعتماديات.

## ترتيب التنفيذ المقترح بعد الموافقة

1. **أمان المكتبة المحلية.** يطابق libsqlite3-sys المضمّن [تنبيه RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0459.html) متوسط الخطورة. يشترط فتح قاعدة محلية وملف WAL معدّين معًا. جرّب رفع rusqlite إلى إصدار يحلّ libsqlite3-sys إلى 0.39.0 أو أحدث، وتحقق من SQLite 3.54.0 على الأقل. اختبر على نسخة معزولة من قاعدة اختبار، مع استيراد المكتبة وسجل التنزيلات والاستئناف، ثم تحقق من إعادة الفتح وسلامة البيانات.
2. **تصحيحات مباشرة.** افصل Tokio وUUID وserde_json عن تصحيحات الواجهة. اختبر انقطاع الاتصال وتجديد التفويض وحفظ الطابور وتبديل التبويبات.
3. **الترقيات الفرعية.** اختبر ضغط الملفات الكبيرة وفكها وأرشيفات الإصدارات السابقة، ثم اختبر استعلامات الواجهة وتحديث التقدم.
4. **تغييرات التوافق.** افصل ترقية الشبكة عن الأرشفة والتشفير وواجهات Windows. اختبر OAuth وطلبات Range والتحقق من البصمات وحماية الحسابات. راجع توافق Vite وإضافة React وTypeScript مع إصدار Node معًا. اختبر الترجمة واتجاه النص والرسوم والجداول والأيقونات في دفعات مستقلة.
5. **الاعتماديات الانتقالية.** حدّث الحزمة الأم أولًا، ثم أعد حساب الشجرة. لا تفرض إصدارًا على أكثر من سلسلة اعتماديات. ميّز الحزم الخاصة بمنصات أخرى عن الملفات المضمّنة في Windows.

قبل كل دفعة، راجع سجل تغييرات الناشر ومتطلبات الأدوات للإصدارات المقترحة، وسجّل خط أساس للأداء. بعد كل دفعة، افحص فرق ملفات القفل والتراخيص ونفّذ اختبارات Run-Dev المحلية والحية وأعد الفحص الأمني. أوقف الدفعة عند أي تراجع واستعد ملفاتها من الالتزام السابق. يتطلب بناء نسخة نهائية جديدة طلبًا صريحًا. لم تُختبر توافقية الترقيات المقترحة بعد، ولا يضمن غياب المطابقات الأمنية خلو الحزم من العيوب.

محرك WebView2 المضمّن 159.0.4402.78 يطابق أعلى إصدار ظهر في [صفحة Microsoft](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) أثناء المراجعة.

## قائمة المرشحين

يرتبط اسم كل مكتبة بصفحة الإصدار في السجل الرسمي.

| الدفعة | السجل | المكتبة | الحالي | المرشح | النوع | فرق الإصدار |
| ---: | --- | --- | --- | --- | --- | --- |
| 1 | cargo | [libsqlite3-sys](https://crates.io/crates/libsqlite3-sys/0.41.0) | 0.30.1 | 0.41.0 | انتقالية | توافق جديد |
| 1 | cargo | [rusqlite](https://crates.io/crates/rusqlite/0.44.0) | 0.32.1 | 0.44.0 | مباشرة | توافق جديد |
| 2 | cargo | [serde_json](https://crates.io/crates/serde_json/1.0.158) | 1.0.157 | 1.0.158 | مباشرة | تصحيح |
| 2 | cargo | [tokio](https://crates.io/crates/tokio/1.55.1) | 1.55.0 | 1.55.1 | مباشرة | تصحيح |
| 2 | cargo | [uuid](https://crates.io/crates/uuid/1.30.1) | 1.30.0 | 1.30.1 | مباشرة | تصحيح |
| 2 | npm | [@radix-ui/react-slot](https://www.npmjs.com/package/@radix-ui/react-slot/v/1.5.6) | 1.5.4 | 1.5.6 | مباشرة | تصحيح |
| 2 | npm | [zustand](https://www.npmjs.com/package/zustand/v/5.1.1) | 5.1.0 | 5.1.1 | مباشرة | تصحيح |
| 3 | cargo | [flate2](https://crates.io/crates/flate2/1.2.0) | 1.1.11 | 1.2.0 | مباشرة | فرعي |
| 3 | npm | [@tanstack/react-query](https://www.npmjs.com/package/@tanstack/react-query/v/5.109.0) | 5.108.9 | 5.109.0 | مباشرة | فرعي |
| 4 | cargo | [lzma-rust2](https://crates.io/crates/lzma-rust2/0.27.0) | 0.19.0 | 0.27.0 | مباشرة | توافق جديد |
| 4 | cargo | [reqwest](https://crates.io/crates/reqwest/0.13.6) | 0.12.28 | 0.13.6 | مباشرة | توافق جديد |
| 4 | cargo | [sevenz-rust2](https://crates.io/crates/sevenz-rust2/0.30.0) | 0.21.6 | 0.30.0 | مباشرة | توافق جديد |
| 4 | cargo | [sha1](https://crates.io/crates/sha1/0.11.0) | 0.10.7 | 0.11.0 | مباشرة | توافق جديد |
| 4 | cargo | [sha2](https://crates.io/crates/sha2/0.11.3) | 0.10.9 | 0.11.3 | مباشرة | توافق جديد |
| 4 | cargo | [windows-sys](https://crates.io/crates/windows-sys/0.101.0) | 0.61.2 | 0.101.0 | مباشرة | توافق جديد |
| 4 | npm | [@tanstack/react-table](https://www.npmjs.com/package/@tanstack/react-table/v/9.3.8) | 8.21.3 | 9.3.8 | مباشرة | توافق جديد |
| 4 | npm | [@vitejs/plugin-react](https://www.npmjs.com/package/@vitejs/plugin-react/v/6.4.0) | 4.7.0 | 6.4.0 | تطوير | توافق جديد |
| 4 | npm | [i18next](https://www.npmjs.com/package/i18next/v/27.2.17) | 26.3.4 | 27.2.17 | مباشرة | توافق جديد |
| 4 | npm | [lucide-react](https://www.npmjs.com/package/lucide-react/v/1.97.0) | 0.468.0 | 1.97.0 | مباشرة | توافق جديد |
| 4 | npm | [motion](https://www.npmjs.com/package/motion/v/15.0.4) | 12.43.0 | 15.0.4 | مباشرة | توافق جديد |
| 4 | npm | [react-i18next](https://www.npmjs.com/package/react-i18next/v/18.0.5) | 15.7.4 | 18.0.5 | مباشرة | توافق جديد |
| 4 | npm | [typescript](https://www.npmjs.com/package/typescript/v/7.1.2) | 5.9.3 | 7.1.2 | تطوير | توافق جديد |
| 4 | npm | [vite](https://www.npmjs.com/package/vite/v/8.4.6) | 6.4.6 | 8.4.6 | تطوير | توافق جديد |
| 5 | cargo | [base64](https://crates.io/crates/base64/0.23.1) | 0.21.7 | 0.23.1 | انتقالية | توافق جديد |
| 5 | cargo | [base64](https://crates.io/crates/base64/0.23.1) | 0.22.1 | 0.23.1 | انتقالية | توافق جديد |
| 5 | cargo | [bitflags](https://crates.io/crates/bitflags/2.13.4) | 2.13.2 | 2.13.4 | انتقالية | تصحيح |
| 5 | cargo | [block-buffer](https://crates.io/crates/block-buffer/0.12.3) | 0.10.4 | 0.12.3 | انتقالية | توافق جديد |
| 5 | cargo | [cc](https://crates.io/crates/cc/1.16.0) | 1.15.0 | 1.16.0 | انتقالية | فرعي |
| 5 | cargo | [cfb](https://crates.io/crates/cfb/0.17.0) | 0.14.0 | 0.17.0 | انتقالية | توافق جديد |
| 5 | cargo | [cpufeatures](https://crates.io/crates/cpufeatures/0.3.2) | 0.2.17 | 0.3.2 | انتقالية | توافق جديد |
| 5 | cargo | [crypto-common](https://crates.io/crates/crypto-common/0.2.2) | 0.1.7 | 0.2.2 | انتقالية | توافق جديد |
| 5 | cargo | [digest](https://crates.io/crates/digest/0.11.3) | 0.10.7 | 0.11.3 | انتقالية | توافق جديد |
| 5 | cargo | [dlopen2](https://crates.io/crates/dlopen2/0.9.0) | 0.8.2 | 0.9.0 | انتقالية | توافق جديد |
| 5 | cargo | [dlopen2_derive](https://crates.io/crates/dlopen2_derive/0.5.0) | 0.4.3 | 0.5.0 | انتقالية | توافق جديد |
| 5 | cargo | [dtoa-short](https://crates.io/crates/dtoa-short/0.4.0) | 0.3.5 | 0.4.0 | انتقالية | توافق جديد |
| 5 | cargo | [field-offset](https://crates.io/crates/field-offset/0.3.8) | 0.3.7 | 0.3.8 | انتقالية | تصحيح |
| 5 | cargo | [foreign-types](https://crates.io/crates/foreign-types/0.5.0) | 0.3.2 | 0.5.0 | انتقالية | توافق جديد |
| 5 | cargo | [foreign-types-shared](https://crates.io/crates/foreign-types-shared/0.3.1) | 0.1.1 | 0.3.1 | انتقالية | توافق جديد |
| 5 | cargo | [generic-array](https://crates.io/crates/generic-array/1.4.5) | 0.14.7 | 1.4.5 | انتقالية | توافق جديد |
| 5 | cargo | [getrandom](https://crates.io/crates/getrandom/0.4.4) | 0.2.17 | 0.4.4 | انتقالية | توافق جديد |
| 5 | cargo | [getrandom](https://crates.io/crates/getrandom/0.4.4) | 0.3.4 | 0.4.4 | انتقالية | توافق جديد |
| 5 | cargo | [hashbrown](https://crates.io/crates/hashbrown/0.17.2) | 0.12.3 | 0.17.2 | انتقالية | توافق جديد |
| 5 | cargo | [hashbrown](https://crates.io/crates/hashbrown/0.17.2) | 0.14.5 | 0.17.2 | انتقالية | توافق جديد |
| 5 | cargo | [hashlink](https://crates.io/crates/hashlink/0.12.3) | 0.9.1 | 0.12.3 | انتقالية | توافق جديد |
| 5 | cargo | [hyper-util](https://crates.io/crates/hyper-util/0.1.23) | 0.1.22 | 0.1.23 | انتقالية | تصحيح |
| 5 | cargo | [indexmap](https://crates.io/crates/indexmap/2.15.0) | 1.9.3 | 2.15.0 | انتقالية | توافق جديد |
| 5 | cargo | [jni](https://crates.io/crates/jni/0.22.5) | 0.21.1 | 0.22.5 | انتقالية | توافق جديد |
| 5 | cargo | [jni-sys](https://crates.io/crates/jni-sys/0.4.1) | 0.3.1 | 0.4.1 | انتقالية | توافق جديد |
| 5 | cargo | [js-sys](https://crates.io/crates/js-sys/0.3.108) | 0.3.107 | 0.3.108 | انتقالية | تصحيح |
| 5 | cargo | [json-patch](https://crates.io/crates/json-patch/6.0.0) | 5.0.0 | 6.0.0 | انتقالية | توافق جديد |
| 5 | cargo | [libredox](https://crates.io/crates/libredox/0.2.3) | 0.1.25 | 0.2.3 | انتقالية | توافق جديد |
| 5 | cargo | [lock_api](https://crates.io/crates/lock_api/0.5.0) | 0.4.14 | 0.5.0 | انتقالية | توافق جديد |
| 5 | cargo | [miniz_oxide](https://crates.io/crates/miniz_oxide/0.9.1) | 0.8.9 | 0.9.1 | انتقالية | توافق جديد |
| 5 | cargo | [num_enum](https://crates.io/crates/num_enum/0.7.7) | 0.7.6 | 0.7.7 | انتقالية | تصحيح |
| 5 | cargo | [num_enum_derive](https://crates.io/crates/num_enum_derive/0.7.7) | 0.7.6 | 0.7.7 | انتقالية | تصحيح |
| 5 | cargo | [parking_lot](https://crates.io/crates/parking_lot/0.13.0) | 0.12.5 | 0.13.0 | انتقالية | توافق جديد |
| 5 | cargo | [parking_lot_core](https://crates.io/crates/parking_lot_core/0.10.0) | 0.9.12 | 0.10.0 | انتقالية | توافق جديد |
| 5 | cargo | [plist](https://crates.io/crates/plist/1.11.1) | 1.11.0 | 1.11.1 | انتقالية | تصحيح |
| 5 | cargo | [proc-macro2](https://crates.io/crates/proc-macro2/1.0.113) | 1.0.107 | 1.0.113 | انتقالية | تصحيح |
| 5 | cargo | [quick-xml](https://crates.io/crates/quick-xml/0.43.0) | 0.42.0 | 0.43.0 | انتقالية | توافق جديد |
| 5 | cargo | [r-efi](https://crates.io/crates/r-efi/7.2.0) | 5.3.0 | 7.2.0 | انتقالية | توافق جديد |
| 5 | cargo | [redox_syscall](https://crates.io/crates/redox_syscall/0.10.0) | 0.5.18 | 0.10.0 | انتقالية | توافق جديد |
| 5 | cargo | [reqwest](https://crates.io/crates/reqwest/0.13.6) | 0.13.5 | 0.13.6 | انتقالية | تصحيح |
| 5 | cargo | [schemars](https://crates.io/crates/schemars/1.2.3) | 0.8.22 | 1.2.3 | انتقالية | توافق جديد |
| 5 | cargo | [schemars_derive](https://crates.io/crates/schemars_derive/1.2.3) | 0.8.22 | 1.2.3 | انتقالية | توافق جديد |
| 5 | cargo | [selectors](https://crates.io/crates/selectors/0.44.0) | 0.41.0 | 0.44.0 | انتقالية | توافق جديد |
| 5 | cargo | [serde_derive_internals](https://crates.io/crates/serde_derive_internals/0.30.0) | 0.29.1 | 0.30.0 | انتقالية | توافق جديد |
| 5 | cargo | [servo_arc](https://crates.io/crates/servo_arc/0.7.0) | 0.5.0 | 0.7.0 | انتقالية | توافق جديد |
| 5 | cargo | [smallvec](https://crates.io/crates/smallvec/2.0.0) | 1.16.7 | 2.0.0 | انتقالية | توافق جديد |
| 5 | cargo | [syn](https://crates.io/crates/syn/3.0.14) | 2.0.119 | 3.0.14 | انتقالية | توافق جديد |
| 5 | cargo | [syn](https://crates.io/crates/syn/3.0.14) | 3.0.10 | 3.0.14 | انتقالية | تصحيح |
| 5 | cargo | [system-deps](https://crates.io/crates/system-deps/10.0.0) | 7.0.8 | 10.0.0 | انتقالية | توافق جديد |
| 5 | cargo | [system-deps](https://crates.io/crates/system-deps/10.0.0) | 9.0.1 | 10.0.0 | انتقالية | توافق جديد |
| 5 | cargo | [tao](https://crates.io/crates/tao/0.38.1) | 0.38.0 | 0.38.1 | انتقالية | تصحيح |
| 5 | cargo | [target-lexicon](https://crates.io/crates/target-lexicon/0.13.6) | 0.13.5 | 0.13.6 | انتقالية | تصحيح |
| 5 | cargo | [thiserror](https://crates.io/crates/thiserror/2.0.28) | 1.0.69 | 2.0.28 | انتقالية | توافق جديد |
| 5 | cargo | [thiserror](https://crates.io/crates/thiserror/2.0.28) | 2.0.24 | 2.0.28 | انتقالية | تصحيح |
| 5 | cargo | [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.28) | 1.0.69 | 2.0.28 | انتقالية | توافق جديد |
| 5 | cargo | [thiserror-impl](https://crates.io/crates/thiserror-impl/2.0.28) | 2.0.24 | 2.0.28 | انتقالية | تصحيح |
| 5 | cargo | [tower-http](https://crates.io/crates/tower-http/0.7.1) | 0.6.11 | 0.7.1 | انتقالية | توافق جديد |
| 5 | cargo | [tray-icon](https://crates.io/crates/tray-icon/0.29.0) | 0.27.0 | 0.29.0 | انتقالية | توافق جديد |
| 5 | cargo | [walkdir](https://crates.io/crates/walkdir/3.1.1) | 2.5.1 | 3.1.1 | انتقالية | توافق جديد |
| 5 | cargo | [wasi](https://crates.io/crates/wasi/0.14.7+wasi-0.2.4) | 0.11.1+wasi-snapshot-preview1 | 0.14.7+wasi-0.2.4 | انتقالية | توافق جديد |
| 5 | cargo | [wasip2](https://crates.io/crates/wasip2/2.0.2+wasi-0.2.12) | 1.0.4+wasi-0.2.12 | 2.0.2+wasi-0.2.12 | انتقالية | توافق جديد |
| 5 | cargo | [wasm-bindgen](https://crates.io/crates/wasm-bindgen/0.2.131) | 0.2.130 | 0.2.131 | انتقالية | تصحيح |
| 5 | cargo | [wasm-bindgen-futures](https://crates.io/crates/wasm-bindgen-futures/0.4.81) | 0.4.80 | 0.4.81 | انتقالية | تصحيح |
| 5 | cargo | [wasm-bindgen-macro](https://crates.io/crates/wasm-bindgen-macro/0.2.131) | 0.2.130 | 0.2.131 | انتقالية | تصحيح |
| 5 | cargo | [wasm-bindgen-macro-support](https://crates.io/crates/wasm-bindgen-macro-support/0.2.131) | 0.2.130 | 0.2.131 | انتقالية | تصحيح |
| 5 | cargo | [wasm-bindgen-shared](https://crates.io/crates/wasm-bindgen-shared/0.2.131) | 0.2.130 | 0.2.131 | انتقالية | تصحيح |
| 5 | cargo | [wasm-streams](https://crates.io/crates/wasm-streams/0.7.1) | 0.4.2 | 0.7.1 | انتقالية | توافق جديد |
| 5 | cargo | [wasm-streams](https://crates.io/crates/wasm-streams/0.7.1) | 0.5.0 | 0.7.1 | انتقالية | توافق جديد |
| 5 | cargo | [web-sys](https://crates.io/crates/web-sys/0.3.108) | 0.3.107 | 0.3.108 | انتقالية | تصحيح |
| 5 | cargo | [window-vibrancy](https://crates.io/crates/window-vibrancy/0.9.0) | 0.8.1 | 0.9.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows](https://crates.io/crates/windows/0.101.0) | 0.62.2 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-collections](https://crates.io/crates/windows-collections/0.101.0) | 0.3.2 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-core](https://crates.io/crates/windows-core/0.101.0) | 0.62.2 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-future](https://crates.io/crates/windows-future/0.101.0) | 0.3.2 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-implement](https://crates.io/crates/windows-implement/0.101.0) | 0.60.2 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-interface](https://crates.io/crates/windows-interface/0.101.0) | 0.59.3 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-link](https://crates.io/crates/windows-link/0.101.0) | 0.100.0 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-link](https://crates.io/crates/windows-link/0.101.0) | 0.2.1 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-numerics](https://crates.io/crates/windows-numerics/0.101.0) | 0.3.1 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-result](https://crates.io/crates/windows-result/0.101.0) | 0.4.1 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-strings](https://crates.io/crates/windows-strings/0.101.0) | 0.5.1 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-sys](https://crates.io/crates/windows-sys/0.101.0) | 0.45.0 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-sys](https://crates.io/crates/windows-sys/0.101.0) | 0.52.0 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-targets](https://crates.io/crates/windows-targets/0.53.5) | 0.42.2 | 0.53.5 | انتقالية | توافق جديد |
| 5 | cargo | [windows-targets](https://crates.io/crates/windows-targets/0.53.5) | 0.52.6 | 0.53.5 | انتقالية | توافق جديد |
| 5 | cargo | [windows-threading](https://crates.io/crates/windows-threading/0.101.0) | 0.2.1 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows-version](https://crates.io/crates/windows-version/0.101.0) | 0.1.7 | 0.101.0 | انتقالية | توافق جديد |
| 5 | cargo | [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.53.1) | 0.42.2 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_aarch64_gnullvm](https://crates.io/crates/windows_aarch64_gnullvm/0.53.1) | 0.52.6 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.53.1) | 0.42.2 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_aarch64_msvc](https://crates.io/crates/windows_aarch64_msvc/0.53.1) | 0.52.6 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.53.1) | 0.42.2 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_i686_gnu](https://crates.io/crates/windows_i686_gnu/0.53.1) | 0.52.6 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_i686_gnullvm](https://crates.io/crates/windows_i686_gnullvm/0.53.1) | 0.52.6 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.53.1) | 0.42.2 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_i686_msvc](https://crates.io/crates/windows_i686_msvc/0.53.1) | 0.52.6 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.53.1) | 0.42.2 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_x86_64_gnu](https://crates.io/crates/windows_x86_64_gnu/0.53.1) | 0.52.6 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.53.1) | 0.42.2 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_x86_64_gnullvm](https://crates.io/crates/windows_x86_64_gnullvm/0.53.1) | 0.52.6 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.53.1) | 0.42.2 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [windows_x86_64_msvc](https://crates.io/crates/windows_x86_64_msvc/0.53.1) | 0.52.6 | 0.53.1 | انتقالية | توافق جديد |
| 5 | cargo | [wit-bindgen](https://crates.io/crates/wit-bindgen/0.64.1) | 0.57.1 | 0.64.1 | انتقالية | توافق جديد |
| 5 | cargo | [wry](https://crates.io/crates/wry/0.58.3) | 0.58.2 | 0.58.3 | انتقالية | تصحيح |
| 5 | npm | [@babel/code-frame](https://www.npmjs.com/package/@babel/code-frame/v/8.1.8) | 7.29.20 | 8.1.8 | انتقالية | توافق جديد |
| 5 | npm | [@babel/compat-data](https://www.npmjs.com/package/@babel/compat-data/v/8.1.7) | 7.29.17 | 8.1.7 | انتقالية | توافق جديد |
| 5 | npm | [@babel/core](https://www.npmjs.com/package/@babel/core/v/8.1.9) | 7.29.21 | 8.1.9 | انتقالية | توافق جديد |
| 5 | npm | [@babel/generator](https://www.npmjs.com/package/@babel/generator/v/8.1.9) | 7.29.21 | 8.1.9 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helper-compilation-targets](https://www.npmjs.com/package/@babel/helper-compilation-targets/v/8.1.5) | 7.29.17 | 8.1.5 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helper-globals](https://www.npmjs.com/package/@babel/helper-globals/v/8.1.7) | 7.29.17 | 8.1.7 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helper-module-imports](https://www.npmjs.com/package/@babel/helper-module-imports/v/8.1.5) | 7.29.17 | 8.1.5 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helper-module-transforms](https://www.npmjs.com/package/@babel/helper-module-transforms/v/8.1.8) | 7.29.20 | 8.1.8 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helper-plugin-utils](https://www.npmjs.com/package/@babel/helper-plugin-utils/v/8.1.5) | 7.29.17 | 8.1.5 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helper-string-parser](https://www.npmjs.com/package/@babel/helper-string-parser/v/8.1.8) | 7.29.20 | 8.1.8 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helper-validator-identifier](https://www.npmjs.com/package/@babel/helper-validator-identifier/v/8.1.8) | 7.29.20 | 8.1.8 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helper-validator-option](https://www.npmjs.com/package/@babel/helper-validator-option/v/8.1.5) | 7.29.17 | 8.1.5 | انتقالية | توافق جديد |
| 5 | npm | [@babel/helpers](https://www.npmjs.com/package/@babel/helpers/v/8.1.8) | 7.29.20 | 8.1.8 | انتقالية | توافق جديد |
| 5 | npm | [@babel/parser](https://www.npmjs.com/package/@babel/parser/v/8.1.9) | 7.29.21 | 8.1.9 | انتقالية | توافق جديد |
| 5 | npm | [@babel/runtime](https://www.npmjs.com/package/@babel/runtime/v/8.1.8) | 7.29.20 | 8.1.8 | انتقالية | توافق جديد |
| 5 | npm | [@babel/template](https://www.npmjs.com/package/@babel/template/v/8.1.5) | 7.29.17 | 8.1.5 | انتقالية | توافق جديد |
| 5 | npm | [@babel/traverse](https://www.npmjs.com/package/@babel/traverse/v/8.1.8) | 7.29.20 | 8.1.8 | انتقالية | توافق جديد |
| 5 | npm | [@babel/types](https://www.npmjs.com/package/@babel/types/v/8.1.8) | 7.29.20 | 8.1.8 | انتقالية | توافق جديد |
| 5 | npm | [@emnapi/wasi-threads](https://www.npmjs.com/package/@emnapi/wasi-threads/v/2.3.1) | 1.2.3 | 2.3.1 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/aix-ppc64](https://www.npmjs.com/package/@esbuild/aix-ppc64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/android-arm](https://www.npmjs.com/package/@esbuild/android-arm/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/android-arm64](https://www.npmjs.com/package/@esbuild/android-arm64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/android-x64](https://www.npmjs.com/package/@esbuild/android-x64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/darwin-arm64](https://www.npmjs.com/package/@esbuild/darwin-arm64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/darwin-x64](https://www.npmjs.com/package/@esbuild/darwin-x64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/freebsd-arm64](https://www.npmjs.com/package/@esbuild/freebsd-arm64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/freebsd-x64](https://www.npmjs.com/package/@esbuild/freebsd-x64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-arm](https://www.npmjs.com/package/@esbuild/linux-arm/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-arm64](https://www.npmjs.com/package/@esbuild/linux-arm64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-ia32](https://www.npmjs.com/package/@esbuild/linux-ia32/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-loong64](https://www.npmjs.com/package/@esbuild/linux-loong64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-mips64el](https://www.npmjs.com/package/@esbuild/linux-mips64el/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-ppc64](https://www.npmjs.com/package/@esbuild/linux-ppc64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-riscv64](https://www.npmjs.com/package/@esbuild/linux-riscv64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-s390x](https://www.npmjs.com/package/@esbuild/linux-s390x/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/linux-x64](https://www.npmjs.com/package/@esbuild/linux-x64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/netbsd-arm64](https://www.npmjs.com/package/@esbuild/netbsd-arm64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/netbsd-x64](https://www.npmjs.com/package/@esbuild/netbsd-x64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/openbsd-arm64](https://www.npmjs.com/package/@esbuild/openbsd-arm64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/openbsd-x64](https://www.npmjs.com/package/@esbuild/openbsd-x64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/openharmony-arm64](https://www.npmjs.com/package/@esbuild/openharmony-arm64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/sunos-x64](https://www.npmjs.com/package/@esbuild/sunos-x64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/win32-arm64](https://www.npmjs.com/package/@esbuild/win32-arm64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/win32-ia32](https://www.npmjs.com/package/@esbuild/win32-ia32/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@esbuild/win32-x64](https://www.npmjs.com/package/@esbuild/win32-x64/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [@napi-rs/wasm-runtime](https://www.npmjs.com/package/@napi-rs/wasm-runtime/v/1.3.1) | 1.2.2 | 1.3.1 | انتقالية | فرعي |
| 5 | npm | [@radix-ui/utils](https://www.npmjs.com/package/@radix-ui/utils/v/0.0.8) | 0.0.6 | 0.0.8 | انتقالية | تصحيح |
| 5 | npm | [@rolldown/pluginutils](https://www.npmjs.com/package/@rolldown/pluginutils/v/1.1.2) | 1.0.0-beta.27 | 1.1.2 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-android-arm-eabi](https://www.npmjs.com/package/@rollup/rollup-android-arm-eabi/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-android-arm64](https://www.npmjs.com/package/@rollup/rollup-android-arm64/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-android-x64](https://www.npmjs.com/package/@rollup/rollup-android-x64/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-darwin-arm64](https://www.npmjs.com/package/@rollup/rollup-darwin-arm64/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-darwin-x64](https://www.npmjs.com/package/@rollup/rollup-darwin-x64/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-freebsd-arm64](https://www.npmjs.com/package/@rollup/rollup-freebsd-arm64/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-freebsd-x64](https://www.npmjs.com/package/@rollup/rollup-freebsd-x64/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-arm-gnueabihf](https://www.npmjs.com/package/@rollup/rollup-linux-arm-gnueabihf/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-arm-musleabihf](https://www.npmjs.com/package/@rollup/rollup-linux-arm-musleabihf/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-arm64-gnu](https://www.npmjs.com/package/@rollup/rollup-linux-arm64-gnu/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-arm64-musl](https://www.npmjs.com/package/@rollup/rollup-linux-arm64-musl/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-loong64-gnu](https://www.npmjs.com/package/@rollup/rollup-linux-loong64-gnu/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-loong64-musl](https://www.npmjs.com/package/@rollup/rollup-linux-loong64-musl/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-ppc64-gnu](https://www.npmjs.com/package/@rollup/rollup-linux-ppc64-gnu/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-ppc64-musl](https://www.npmjs.com/package/@rollup/rollup-linux-ppc64-musl/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-riscv64-gnu](https://www.npmjs.com/package/@rollup/rollup-linux-riscv64-gnu/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-riscv64-musl](https://www.npmjs.com/package/@rollup/rollup-linux-riscv64-musl/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-s390x-gnu](https://www.npmjs.com/package/@rollup/rollup-linux-s390x-gnu/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-x64-gnu](https://www.npmjs.com/package/@rollup/rollup-linux-x64-gnu/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-linux-x64-musl](https://www.npmjs.com/package/@rollup/rollup-linux-x64-musl/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-openbsd-x64](https://www.npmjs.com/package/@rollup/rollup-openbsd-x64/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-openharmony-arm64](https://www.npmjs.com/package/@rollup/rollup-openharmony-arm64/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-win32-arm64-msvc](https://www.npmjs.com/package/@rollup/rollup-win32-arm64-msvc/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-win32-ia32-msvc](https://www.npmjs.com/package/@rollup/rollup-win32-ia32-msvc/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-win32-x64-gnu](https://www.npmjs.com/package/@rollup/rollup-win32-x64-gnu/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@rollup/rollup-win32-x64-msvc](https://www.npmjs.com/package/@rollup/rollup-win32-x64-msvc/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [@tanstack/query-core](https://www.npmjs.com/package/@tanstack/query-core/v/5.109.0) | 5.108.9 | 5.109.0 | انتقالية | فرعي |
| 5 | npm | [@tanstack/table-core](https://www.npmjs.com/package/@tanstack/table-core/v/9.3.8) | 8.21.3 | 9.3.8 | انتقالية | توافق جديد |
| 5 | npm | [@tybys/wasm-util](https://www.npmjs.com/package/@tybys/wasm-util/v/0.11.3) | 0.10.3 | 0.11.3 | انتقالية | توافق جديد |
| 5 | npm | [baseline-browser-mapping](https://www.npmjs.com/package/baseline-browser-mapping/v/2.11.46) | 2.11.45 | 2.11.46 | انتقالية | تصحيح |
| 5 | npm | [browserslist](https://www.npmjs.com/package/browserslist/v/4.30.0) | 4.29.6 | 4.30.0 | انتقالية | فرعي |
| 5 | npm | [electron-to-chromium](https://www.npmjs.com/package/electron-to-chromium/v/1.5.517) | 1.5.513 | 1.5.517 | انتقالية | تصحيح |
| 5 | npm | [esbuild](https://www.npmjs.com/package/esbuild/v/0.28.2) | 0.25.12 | 0.28.2 | انتقالية | توافق جديد |
| 5 | npm | [framer-motion](https://www.npmjs.com/package/framer-motion/v/15.0.4) | 12.43.0 | 15.0.4 | انتقالية | توافق جديد |
| 5 | npm | [html-parse-stringify](https://www.npmjs.com/package/html-parse-stringify/v/4.0.1) | 3.1.0 | 4.0.1 | انتقالية | توافق جديد |
| 5 | npm | [js-tokens](https://www.npmjs.com/package/js-tokens/v/10.0.3) | 4.0.0 | 10.0.3 | انتقالية | توافق جديد |
| 5 | npm | [lru-cache](https://www.npmjs.com/package/lru-cache/v/11.6.8) | 5.1.1 | 11.6.8 | انتقالية | توافق جديد |
| 5 | npm | [magic-string](https://www.npmjs.com/package/magic-string/v/1.5.4) | 1.5.1 | 1.5.4 | انتقالية | تصحيح |
| 5 | npm | [motion-dom](https://www.npmjs.com/package/motion-dom/v/15.0.4) | 12.43.0 | 15.0.4 | انتقالية | توافق جديد |
| 5 | npm | [motion-utils](https://www.npmjs.com/package/motion-utils/v/15.0.4) | 12.39.0 | 15.0.4 | انتقالية | توافق جديد |
| 5 | npm | [nanoid](https://www.npmjs.com/package/nanoid/v/6.0.2) | 3.3.20 | 6.0.2 | انتقالية | توافق جديد |
| 5 | npm | [node-releases](https://www.npmjs.com/package/node-releases/v/2.0.71) | 2.0.70 | 2.0.71 | انتقالية | تصحيح |
| 5 | npm | [react-redux](https://www.npmjs.com/package/react-redux/v/9.3.3) | 9.3.2 | 9.3.3 | انتقالية | تصحيح |
| 5 | npm | [react-refresh](https://www.npmjs.com/package/react-refresh/v/0.19.0) | 0.17.0 | 0.19.0 | انتقالية | توافق جديد |
| 5 | npm | [reselect](https://www.npmjs.com/package/reselect/v/5.4.0) | 5.2.0 | 5.4.0 | انتقالية | فرعي |
| 5 | npm | [rollup](https://www.npmjs.com/package/rollup/v/5.2.1) | 4.71.1 | 5.2.1 | انتقالية | توافق جديد |
| 5 | npm | [semver](https://www.npmjs.com/package/semver/v/7.8.6) | 6.3.2 | 7.8.6 | انتقالية | توافق جديد |
| 5 | npm | [tslib](https://www.npmjs.com/package/tslib/v/2.9.1) | 2.8.1 | 2.9.1 | انتقالية | فرعي |
| 5 | npm | [undici-types](https://www.npmjs.com/package/undici-types/v/8.14.1) | 8.9.0 | 8.14.1 | انتقالية | فرعي |
| 5 | npm | [update-browserslist-db](https://www.npmjs.com/package/update-browserslist-db/v/1.4.1) | 1.4.0 | 1.4.1 | انتقالية | تصحيح |
| 5 | npm | [yallist](https://www.npmjs.com/package/yallist/v/5.0.0) | 3.1.1 | 5.0.0 | انتقالية | توافق جديد |
