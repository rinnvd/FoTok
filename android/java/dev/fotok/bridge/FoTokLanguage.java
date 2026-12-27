package dev.fotok.bridge;

import android.content.Context;
import android.content.SharedPreferences;
import android.content.res.Configuration;
import android.os.Build;
import java.util.Locale;

/** Resolves and applies the language used by FoTok UI surfaces. */
public final class FoTokLanguage {
  public static final String AUTO = "auto";
  public static final String ENGLISH = "en";
  public static final String INDONESIAN = "id";

  private static final String KEY_LANGUAGE = "fotok.ui.language";
  private static final String PREFERENCES = "fotok";
  private static final int ENGLISH_TRANSLATION = 1;
  private static final int INDONESIAN_TRANSLATION = 2;
  private static Context applicationContext;

  private static final String[][] ENGLISH_TEXT = {
    {"Проверить обновления", "Check for updates", "Periksa pembaruan"},
    {"Время в сообщениях", "Time in messages", "Waktu di pesan"},
    {"Показывать время отправки после текста, как в Telegram", "Show the sent time after the text, like in Telegram", "Tampilkan waktu kirim setelah teks, seperti di Telegram"},
    {"Показывать все баблы", "Show all bubbles", "Tampilkan semua gelembung"},
    {"Все стили в меню выбора, включая скрытые и просроченные", "All styles in the picker, including hidden and expired styles", "Semua gaya di pemilih, termasuk gaya tersembunyi dan kedaluwarsa"},
    {"Все баблы", "All bubbles", "Semua gelembung"},
    {"Сессия недоступна. Войдите в аккаунт и повторите попытку.", "Session unavailable. Sign in and try again.", "Sesi tidak tersedia. Masuk dan coba lagi."},
    {"JSON текущей сессии", "Current session JSON", "JSON sesi saat ini"},
    {"Скопировать токен", "Copy token", "Salin token"},
    {"Пока недоступно", "Currently unavailable", "Saat ini tidak tersedia"},
    {"Если вас просят прислать токен, у вас пытаются украсть аккаунт. Никому его не отправляйте. Если не знаете, зачем он нужен, закройте это окно.", "If someone asks you to send your token, they are trying to steal your account. Never send it to anyone. If you’re unsure what it’s for, close this window.", "Jika seseorang memintamu mengirim token, mereka sedang mencoba mencuri akunmu. Jangan pernah mengirimkannya kepada siapa pun. Jika kamu tidak yakin kegunaannya, tutup jendela ini."},
    {"Новые подписчики", "New followers", "Pengikut baru"},
    {"Упоминания и отметки", "Mentions and tags", "Sebutan dan tag"},
    {"Ответы на репосты", "Replies to reposts", "Balasan repost"},
    {"Ответы на комментарии", "Replies to comments", "Balasan komentar"},
    {"Комментарии к публикациям", "Comments on posts", "Komentar pada postingan"},
    {"Новые публикации", "New posts", "Postingan baru"},
    {"Просмотры профиля", "Profile views", "Kunjungan profil"},
    {"Прочая активность", "Other activity", "Aktivitas lain"},
    {"Скрыть всю активность", "Hide all activity notifications", "Sembunyikan semua notifikasi aktivitas"},
    {"Скрывать уведомления", "Hide notifications", "Sembunyikan notifikasi"},
    {"* Для лайков и части TikTok-интерфейса нужен перезапуск", "* Restart TikTok to update likes and some interface elements", "* Mulai ulang TikTok untuk memperbarui suka dan beberapa elemen antarmuka"},
    {"* Требует перезапуска TikTok", "* Requires a TikTok restart", "* Perlu memulai ulang TikTok"},
    {"3x скорость видео*", "3x video speed*", "Kecepatan video 3x*"},
    {"3× скорость видео*", "3× video speed*", "Kecepatan video 3×*"},
    {"Автоперевод*", "Auto translate*", "Terjemahan otomatis*"},
    {"Автопрокрутка FYP*", "Auto-scroll FYP*", "Gulir otomatis FYP*"},
    {"Автострик*", "Auto streak*", "Streak otomatis*"},
    {"Автоматически продлевает серии", "Extends streaks automatically", "Memperpanjang streak secara otomatis"},
    {"Автоматически листает видео", "Automatically advances videos", "Lanjut ke video berikutnya secara otomatis"},
    {"Адаптивная иконка FoTok", "Adaptive FoTok icon", "Ikon adaptif FoTok"},
    {"Активно: ", "Active: ", "Aktif: "},
    {"Анимированные стикеры", "Animated stickers", "Stiker animasi"},
    {"Бирюзовый", "Cyan", "Sian"},
    {"Благодарности", "Credits", "Kredit"},
    {"Введи свой цвет или оставь готовый", "Enter a color or choose a preset", "Masukkan warna atau pilih preset"},
    {"Весь интерфейс", "Entire interface", "Seluruh antarmuka"},
    {"Видео в ленте", "Videos in the feed", "Video di feed"},
    {"Вкладки и нижние иконки", "Tabs and bottom icons", "Tab dan ikon bawah"},
    {"Вызвать", "Run", "Jalankan"},
    {"Выбор качества видео", "Video quality picker", "Pemilih kualitas video"},
    {"Голосовые комментарии*", "Voice comments*", "Komentar suara*"},
    {"Графит", "Graphite", "Grafit"},
    {"Желтый", "Yellow", "Kuning"},
    {"Загрузить RSS сейчас", "Load RSS now", "Muat RSS sekarang"},
    {"Закрыть", "Close", "Tutup"},
    {"Запрещённые слова", "Blocked words", "Kata yang diblokir"},
    {"Запрещённые слова в никах", "Blocked words in usernames", "Kata yang diblokir di nama pengguna"},
    {"Зеленый", "Green", "Hijau"},
    {"Золото", "Gold", "Emas"},
    {"HEX цвет", "HEX color", "Warna HEX"},
    {"Изменения применятся после повторного открытия комментариев", "Changes apply after reopening comments", "Perubahan berlaku setelah membuka kembali komentar"},
    {"Изменить цвет лайков", "Change like color", "Ubah warna suka"},
    {"Иконка FoTok от moloo4ni", "FoTok icon by moloo4ni", "Ikon FoTok oleh moloo4ni"},
    {"Иконка приложения", "App icon", "Ikon aplikasi"},
    {"Иконки", "Icons", "Ikon"},
    {"Подбирать цвета TikTok под обои телефона", "Match TikTok’s colors to your phone wallpaper", "Cocokkan warna TikTok dengan wallpaper ponselmu"},
    {"Стиль Material You", "Material You style", "Gaya Material You"},
    {"Как в Android", "Same as Android", "Sama seperti Android"},
    {"%1$s · При включённом Material You", "%1$s · Applies when Material You is on", "%1$s · Aktif saat Material You menyala"},
    {"Иконки интерфейса", "Interface icons", "Ikon antarmuka"},
    {"Имя в чате", "Display name", "Nama tampilan"},
    {"Инбокс и сообщения FoTok news", "FoTok news inbox and messages", "Kotak masuk dan pesan FoTok news"},
    {"Информация скопирована", "Device info copied", "Info perangkat disalin"},
    {"Индиго", "Indigo", "Nila"},
    {"Инфо об устройстве", "Device info", "Info perangkat"},
    {"Инспектор интерфейса", "Interface inspector", "Inspektur antarmuka"},
    {"Источники RSS", "RSS sources", "Sumber RSS"},
    {"Как в TikTok", "Same as TikTok", "Sama seperti TikTok"},
    {"Кнопка JSON в меню сообщений, копирует full debug object", "Adds a JSON action to message menus and copies the full debug object", "Menambahkan aksi JSON ke menu pesan dan menyalin objek debug lengkap"},
    {"Кнопка чата AI в ленте", "AI chat button in the feed", "Tombol obrolan AI di feed"},
    {"Кнопки действий", "Action buttons", "Tombol aksi"},
    {"Копировать", "Copy", "Salin"},
    {"Комментарии", "Comments", "Komentar"},
    {"Комментарии, описания и DM", "Comments, descriptions, and DMs", "Komentar, deskripsi, dan DM"},
    {"Копирует smali, id и координаты касания", "Copies smali, view IDs, and tap coordinates", "Menyalin smali, ID tampilan, dan koordinat ketukan"},
    {"Коралловый", "Coral", "Koral"},
    {"Красный", "Red", "Merah"},
    {"Лавандовый", "Lavender", "Lavender"},
    {"Лайк, репост, избранное и похожие кнопки", "Like, repost, favorites, and similar buttons", "Tombol suka, repost, favorit, dan sejenisnya"},
    {"Лайки и комментарии", "Likes and comments", "Suka dan komentar"},
    {"Лайки, счетчики и блок комментариев", "Likes, counters, and comments", "Suka, penghitung, dan komentar"},
    {"Лайм", "Lime", "Hijau limau"},
    {"Ледяной", "Ice", "Es"},
    {"Логин", "Username", "Nama pengguna"},
    {"Логи приложения", "App logs", "Log aplikasi"},
    {"Максимум символов", "Maximum characters", "Maksimum karakter"},
    {"Малиновый", "Crimson", "Merah tua"},
    {"Медиа отдельно; правила по словам, длине и счётчикам", "Media is separate; rules use words, length, and counters", "Media terpisah; aturan memakai kata, panjang, dan penghitung"},
    {"Меню FoTok и лайки", "FoTok menus and likes", "Menu FoTok dan suka"},
    {"Минимум лайков", "Minimum likes", "Minimum suka"},
    {"Минимум ответов", "Minimum replies", "Minimum balasan"},
    {"Минимум слов", "Minimum words", "Minimum kata"},
    {"Модель, Android и версии приложения", "Model, Android, and app versions", "Model, Android, dan versi aplikasi"},
    {"Мятный", "Mint", "Mint"},
    {"Насыщенные SVG-иконки Font Awesome Free", "Bold Font Awesome Free SVG icons", "Ikon SVG Font Awesome Free tebal"},
    {"Не добавлять просмотр в историю посещений профиля", "Don't add this view to profile view history", "Jangan tambahkan kunjungan ini ke riwayat kunjungan profil"},
    {"Не отправлять свой статус, но видеть статус друзей", "Hide your status while keeping friends' statuses visible", "Sembunyikan statusmu sambil tetap menampilkan status teman"},
    {"Не отправлять своё прочтение, но видеть чужие отметки", "Hide your read receipts while keeping others' receipts visible", "Sembunyikan tanda baca pesanmu sambil tetap menampilkan tanda baca orang lain"},
    {"Не показывать набор текста", "Hide typing status", "Sembunyikan status mengetik"},
    {"Не показывать прочтение", "Hide read receipts", "Sembunyikan tanda baca pesan"},
    {"Не показывать собеседнику, что вы печатаете", "Don't show the other person when you're typing", "Jangan tampilkan ke orang lain saat kamu sedang mengetik"},
    {"Не сообщать автору о просмотре истории", "Don't notify the creator when you view a story", "Jangan beri tahu kreator saat kamu melihat story"},
    {"Нижняя панель", "Bottom bar", "Bilah bawah"},
    {"Ник; разделяй запятой, точкой с запятой или переносом строки", "Separate username rules with commas, semicolons, or new lines", "Pisahkan aturan nama pengguna dengan koma, titik koma, atau baris baru"},
    {"Новости FoTok", "FoTok news", "FoTok news"},
    {"Новости RSS", "RSS news", "Berita RSS"},
    {"Обычная", "Default", "Bawaan"},
    {"Онлайн-статус, сообщения, истории и профили", "Online status, messages, stories, and profiles", "Status online, pesan, story, dan profil"},
    {"Оранжевый", "Orange", "Oranye"},
    {"Оригинальные TikTok-иконки", "Original TikTok icons", "Ikon TikTok asli"},
    {"Лайки", "Likes", "Suka"},
    {"Сердечки в ленте и комментариях", "Hearts in the feed and comments", "Hati di feed dan komentar"},
    {"Входящие", "Inbox", "Kotak masuk"},
    {"Счётчик непрочитанных на нижней панели", "Unread count on the bottom bar", "Jumlah belum dibaca di bilah bawah"},
    {"Подписка", "Follow", "Ikuti"},
    {"Плюс на аватаре автора в ленте", "Plus on the creator’s avatar in the feed", "Tanda plus di avatar kreator di feed"},
    {"Остальной интерфейс не меняется", "The rest of the interface stays unchanged", "Sisa antarmuka tetap tidak berubah"},
    {"Перезапустить TikTok", "Restart TikTok", "Mulai ulang TikTok"},
    {"Подписывайтесь", "Follow the channel", "Ikuti saluran"},
    {"Показывать варианты перед скачиванием", "Show options before downloading", "Tampilkan opsi sebelum mengunduh"},
    {"Последние 300 строк TikTok + FoTok", "Latest 300 TikTok and FoTok log lines", "300 baris log TikTok dan FoTok terbaru"},
    {"Приватность", "Privacy", "Privasi"},
    {"Применить цвет", "Apply color", "Terapkan warna"},
    {"Применить цвет во всем приложении", "Apply the color across the app", "Terapkan warna ke seluruh aplikasi"},
    {"Проверить новости", "Check for news", "Periksa berita"},
    {"Профиль", "Profile", "Profil"},
    {"Профиль новостей через RSS", "News profile from RSS", "Profil berita dari RSS"},
    {"Продолжать воспроизведение вне TikTok", "Continue playback outside TikTok", "Lanjutkan pemutaran di luar TikTok"},
    {"Публикация и сохранение голосовых комментариев", "Post and save voice comments", "Kirim dan simpan komentar suara"},
    {"Работает отдельно от фильтра правил", "Works separately from text rules", "Bekerja terpisah dari aturan teks"},
    {"Разделяй запятой или точкой с запятой; пусто — не учитывать", "Separate with commas or semicolons; leave empty to ignore", "Pisahkan dengan koma atau titik koma; biarkan kosong untuk mengabaikan"},
    {"Регион*", "Region*", "Wilayah*"},
    {"Реклама в ленте", "Ads in the feed", "Iklan di feed"},
    {"Розовый", "Pink", "Merah muda"},
    {"Сбросить цвет", "Reset color", "Atur ulang warna"},
    {"Синий", "Blue", "Biru"},
    {"Скрывать LIVE*", "Hide LIVE*", "Sembunyikan LIVE*"},
    {"Скрывать комментарии с меньшим числом; 0 — не учитывать", "Hide comments below this count; 0 disables the rule", "Sembunyikan komentar di bawah jumlah ini; 0 menonaktifkan aturan"},
    {"Скрывать короткие комментарии; 0 — не учитывать", "Hide short comments; 0 disables the rule", "Sembunyikan komentar pendek; 0 menonaktifkan aturan"},
    {"Скрывать онлайн-статус", "Hide online status", "Sembunyikan status online"},
    {"Скрывать стикеры", "Hide stickers", "Sembunyikan stiker"},
    {"Скрывать слишком длинные; 0 — без ограничения", "Hide overly long comments; 0 removes the limit", "Sembunyikan komentar yang terlalu panjang; 0 menghapus batas"},
    {"Скрывать фото", "Hide photos", "Sembunyikan foto"},
    {"Скрытно смотреть истории", "View stories privately", "Lihat story secara privat"},
    {"Скрытно смотреть профили", "View profiles privately", "Lihat profil secara privat"},
    {"Скрыть AI-кнопку*", "Hide AI button*", "Sembunyikan tombol AI*"},
    {"Скрыть видео*", "Hide videos*", "Sembunyikan video*"},
    {"Скрыть комментарии", "Hide comment count", "Sembunyikan jumlah komentar"},
    {"Скрыть лайки", "Hide like count", "Sembunyikan jumlah suka"},
    {"Скрыть ответы", "Hide reply count", "Sembunyikan jumlah balasan"},
    {"Скрыть просмотры", "Hide view count", "Sembunyikan jumlah tayangan"},
    {"Скрыть рекламу*", "Hide ads*", "Sembunyikan iklan*"},
    {"Скрыть репосты", "Hide repost count", "Sembunyikan jumlah repost"},
    {"Скрыть сохранения", "Hide save count", "Sembunyikan jumlah simpan"},
    {"Скрыть фото в ленте*", "Hide photos in the feed*", "Sembunyikan foto di feed*"},
    {"Создание", "Create", "Buat"},
    {"Сообщения", "Messages", "Pesan"},
    {"Сохранять как ", "Save as ", "Simpan sebagai "},
    {"Сохранять удалённые сообщения", "Keep deleted messages", "Simpan pesan yang dihapus"},
    {"Сохранить", "Save", "Simpan"},
    {"Ссылка на аватар", "Avatar URL", "URL avatar"},
    {"Ссылки через запятую. Пусто: FoTok news", "Comma-separated links. Leave empty for FoTok news", "Tautan dipisahkan koma. Biarkan kosong untuk FoTok news"},
    {"Съемка, публикация и редактор", "Camera, publishing, and editor", "Kamera, publikasi, dan editor"},
    {"Спасибо за помощь с разработкой, исходный код, массовое скачивание офлайн-видео и сохранение стикеров.", "Thanks for development help, source code, bulk offline video downloads, and sticker saving.", "Terima kasih atas bantuan pengembangan, kode sumber, unduhan video offline massal, dan penyimpanan stiker."},
    {"Спасибо за идеи «АвтоОгонька» и выбора качества видео.", "Thanks for the Auto streak renew and video quality picker ideas.", "Terima kasih atas ide pembaruan streak otomatis dan pemilih kualitas video."},
    {"Спасибо за иконку FoTok для GitLab.", "Thanks for the FoTok GitLab icon.", "Terima kasih atas ikon GitLab FoTok."},
    {"Спасибо за логотип FoTok.", "Thanks for the FoTok logo.", "Terima kasih atas logo FoTok."},
    {"Статичные стикеры", "Static stickers", "Stiker statis"},
    {"Только лайки", "Likes only", "Hanya suka"},
    {"Только личные чаты · голосовые и стикеры в кэше", "Direct messages only · voice messages and stickers are cached", "Hanya pesan langsung · pesan suara dan stiker di-cache"},
    {"Только меню FoTok", "FoTok menus only", "Hanya menu FoTok"},
    {"Только правила ниже; фото и стикеры работают отдельно", "Only the rules below; photos and stickers are separate", "Hanya aturan di bawah; foto dan stiker terpisah"},
    {"Удерживайте видео, сдвиньте вниз и отпустите", "Hold the video, slide down, and release", "Tahan video, geser ke bawah, lalu lepaskan"},
    {"Отмена", "Cancel", "Batal"},
    {"Фильтрация комментариев", "Comment filters", "Filter komentar"},
    {"Фильтровать комментарии", "Filter comments", "Filter komentar"},
    {"Фиолетовый", "Purple", "Ungu"},
    {"Фоновое воспроизведение*", "Background playback*", "Pemutaran latar belakang*"},
    {"Фиксация чистого экрана", "Clear Display Lock", "Kunci Clear Display"},
    {"Сохранять чистый экран при перелистывании видео", "Keep Clear Display enabled while scrolling through videos", "Biarkan Clear Display tetap aktif saat menggulir video"},
    {"Формат #RRGGBB или RRGGBB", "Use #RRGGBB or RRGGBB", "Gunakan #RRGGBB atau RRGGBB"},
    {"Фото в ленте", "Photos in the feed", "Foto di feed"},
    {"Цвет карточек и акцентов FoTok", "FoTok card and accent color", "Warna kartu dan aksen FoTok"},
    {"Цвета", "Colors", "Warna"},
    {"Цвета интерфейса", "Interface colors", "Warna antarmuka"},
    {"Цвета интерфейса и лайков", "Interface and like colors", "Warna antarmuka dan suka"},
    {"Чаты, инбокс и связанные кнопки", "Chats, inbox, and related buttons", "Obrolan, kotak masuk, dan tombol terkait"},
    {"Число добавлений видео в избранное", "Video save count", "Jumlah simpan video"},
    {"Число комментариев под видео", "Comment count under videos", "Jumlah komentar di bawah video"},
    {"Число лайков видео и комментариев", "Like count on videos and comments", "Jumlah suka pada video dan komentar"},
    {"Число ответов на комментарии", "Reply count on comments", "Jumlah balasan pada komentar"},
    {"Число просмотров видео", "Video view count", "Jumlah tayangan video"},
    {"Число репостов и отправок", "Repost and share count", "Jumlah repost dan bagikan"},
    {"Чтобы применить настройки", "Apply pending settings", "Terapkan pengaturan tertunda"},
    {"Шапка, кнопки и элементы профиля", "Profile header, buttons, and controls", "Header profil, tombol, dan kontrol"},
    {"Штатная иконка TikTok", "Default TikTok icon", "Ikon TikTok bawaan"},
    {"Штатные иконки приложения", "Default app icons", "Ikon aplikasi bawaan"},
    {"Элементы блока комментариев", "Comment section controls", "Kontrol bagian komentar"},
    {"Элементы live-экранов", "LIVE screen controls", "Kontrol layar LIVE"},
    {"Устройство: ", "Device: ", "Perangkat: "},
    {"\nСборка FoTok: ", "\nFoTok build: ", "\nBuild FoTok: "},
    {"\nРегион: ", "\nRegion: ", "\nWilayah: "},
    {"Язык", "Language", "Bahasa"},
    {"Язык FoTok", "FoTok language", "Bahasa FoTok"},
    {"ISO-код страны: UA, US, RU, DE, JP", "Country ISO code: UA, US, RU, DE, JP", "Kode ISO negara: UA, US, RU, DE, JP"},
    {"UID (можно пусто)", "UID (optional)", "UID (opsional)"},
    {"JSON в меню", "JSON in menus", "JSON di menu"},
    {"JSON-хуки", "JSON hooks", "Hook JSON"},
    {"LIVE в ленте", "LIVE in the feed", "LIVE di feed"},
    {"Material Symbols, Simple Icons, Font Awesome и Solar Icons", "Material Symbols, Simple Icons, Font Awesome, and Solar Icons", "Material Symbols, Simple Icons, Font Awesome, dan Solar Icons"},
    {"RSS, A/B и отладка", "RSS, A/B, and debugging", "Preset, RSS, dan debugging"},
    {"Rounded SVG-иконки Material Design 3", "Rounded Material Design 3 SVG icons", "Ikon SVG Material Design 3 membulat"},
    {"Solar Outline от 480 Design · аккуратные контурные SVG-иконки", "Solar Outline by 480 Design · clean outlined SVG icons", "Solar Outline oleh 480 Design · ikon SVG garis bersih"},
    {"TikTok SVG из Simple Icons, остальные UI-действия в едином стиле Material", "TikTok SVG from Simple Icons with matching Material actions", "SVG TikTok dari Simple Icons dengan aksi Material yang serasi"},
    {"TikTok розовый", "TikTok pink", "Merah muda TikTok"},
    {"UI инспектор", "UI inspector", "Inspektur UI"},
    {"Общие", "General", "Umum"},
    {"Язык, регион и перезапуск", "Language, region, and restart", "Bahasa, wilayah, dan mulai ulang"},
    {"Лента и видео", "Feed and video", "Feed dan video"},
    {"Контент, воспроизведение и счётчики", "Content, playback, and counters", "Konten, pemutaran, dan penghitung"},
    {"Комментарии и сообщения", "Comments and messages", "Komentar dan pesan"},
    {"Фильтры, серии и голосовые комментарии", "Filters, streaks, and voice comments", "Filter, streak, dan komentar suara"},
    {"Статусы, просмотры и удалённые сообщения", "Statuses, views, and deleted messages", "Status, kunjungan, dan pesan yang dihapus"},
    {"Скачивание", "Downloads", "Unduhan"},
    {"Качество видео и форматы стикеров", "Video quality and sticker formats", "Kualitas video dan format stiker"},
    {"Оформление", "Appearance", "Tampilan"},
    {"Иконки, цвета и шрифты", "Icons, colors, and fonts", "Ikon dan warna"},
    {"Beta и отладка", "Beta and debugging", "Beta dan debugging"},
    {"A/B, RSS, JSON и инструменты", "A/B, RSS, JSON, and tools", "Preset, RSS, JSON, dan alat"},
    {"Не удалось открыть раздел", "Couldn’t open section", "Tidak dapat membuka bagian"},
    {"МЕДИА", "MEDIA", "MEDIA"},
    {"ПРАВИЛА", "RULES", "ATURAN"},
    {"СЛОВА", "WORDS", "KATA"},
    {"ID стикера", "Sticker ID", "ID stiker"},
    {"Числовой ID стикера для автострика", "Numeric sticker ID used by auto streak", "ID stiker numerik yang dipakai streak otomatis"},
    {"Скачать", "Download", "Unduh"},
    {"Скачать аватарку", "Download avatar", "Unduh avatar"},
    {"Скачать видео", "Download video", "Unduh video"},
    {"Скачать фото", "Download photo", "Unduh foto"},
    {"Скачать звук", "Download sound", "Unduh suara"},
    {"Скачать стикер", "Download sticker", "Unduh stiker"},
    {"Не удалось перезапустить TikTok", "Unable to restart TikTok", "Tidak dapat memulai ulang TikTok"},
    {"Скрыть контент TikTok You", "Hide TikTok You content", "Sembunyikan konten TikTok You"},
    {"Видео по названию и описанию, а также стикеры", "Videos matched by title or description, plus stickers", "Video yang cocok berdasarkan judul atau deskripsi, plus stiker"},
    {"Новая тема TikTok*", "New TikTok theme*", "Tema TikTok baru*"},
    {"Навигация, диалоги, профиль, комментарии и входящие", "Navigation, dialogs, profile, comments, and inbox", "Navigasi, dialog, profil, komentar, dan kotak masuk"},
    {"Новый профиль TikTok*", "New TikTok profile*", "Profil TikTok baru*"},
    {"Имя слева, аватар справа и новые кнопки профиля", "Name on the left, avatar on the right, and new profile buttons", "Nama di kiri, avatar di kanan, dan tombol profil baru"},
    {"Баннеры профиля*", "Profile banners*", "Banner profil*"},
    {"Обложка в шапке профиля; работает вместе с новым профилем", "Header cover image; works together with the new profile", "Gambar sampul header; berfungsi bersama profil baru"},
    {"Скрыть популярные запросы", "Hide popular searches", "Sembunyikan pencarian populer"},
    {"Блок рекомендаций на экране поиска", "Recommendation block on the search screen", "Blok rekomendasi di layar pencarian"},
    {"Скрыть подсказки стикеров", "Hide sticker suggestions", "Sembunyikan saran stiker"},
    {"При вводе текста в комментариях и личных сообщениях", "While typing in comments and direct messages", "Saat mengetik di komentar dan pesan langsung"},
    {"Скрыть уведомления о лайках видео", "Hide video-like notifications", "Sembunyikan notifikasi suka video"},
    {"«Понравилось ваше видео»", "“Liked your video”", "“Menyukai videomu”"},
    {"Скрыть уведомления о лайках репостов", "Hide repost-like notifications", "Sembunyikan notifikasi suka repost"},
    {"«Понравился ваш репост»", "“Liked your repost”", "“Menyukai repostmu”"},
    {"Скрыть уведомления о лайках комментариев", "Hide comment-like notifications", "Sembunyikan notifikasi suka komentar"},
    {"«Понравился ваш комментарий»", "“Liked your comment”", "“Menyukai komentarmu”"},
    {"Фиксация 2× удержанием", "Hold-and-slide 2× lock", "Kunci 2× tahan dan geser"},
    {"Добавляет 3× в меню скорости", "Adds 3× to the speed menu", "Menambahkan 3× ke menu kecepatan"},
    {"Открывать внешние ссылки напрямую", "Open external links directly", "Buka tautan eksternal langsung"},
    {"Ссылки без трекинга", "Tracking-free links", "Tautan tanpa pelacak"},
    {"Копировать и отправлять прямые ссылки TikTok без рекламных трекеров", "Copy and share direct TikTok links without ad trackers", "Salin dan bagikan tautan TikTok langsung tanpa pelacak iklan"},
    {"Использовать системную яркость", "Use system brightness", "Gunakan kecerahan sistem"},
    {"Сохранять яркость экрана при открытии камеры, видео и LIVE", "Keep your screen brightness when opening the camera, videos, and LIVE", "Pertahankan kecerahan layar saat membuka kamera, video, dan LIVE"},
    {"Ссылки профилей и историй — в системном браузере", "Profile and story links in the system browser", "Tautan profil dan story di browser sistem"},
    {"Спасибо за исходные патчи: отключение обнаружения захвата экрана, фиксацию 2× удержанием и сдвигом, запоминание скорости воспроизведения и прямое открытие внешних ссылок.", "Thanks for the original patches: disable screen capture detection, hold-and-slide 2× lock, remembered playback speed, and opening external links directly.", "Terima kasih atas patch asli: menonaktifkan deteksi tangkapan layar, kunci 2× tahan dan geser, kecepatan pemutaran yang diingat, dan membuka tautan eksternal langsung."},
    {"Новая тема, профиль и баннеры", "New theme, profile, and banners", "Tema baru, profil, dan banner"},
    {" Б", " B", " B"},
    {" Кбит/с", " kbps", " kbps"},
    {" из ", " of ", " dari "},
    {" применены", " applied", " diterapkan"},
    {"%.1f КБ", "%.1f KB", "%.1f KB"},
    {"%.1f МБ", "%.1f MB", "%.1f MB"},
    {"30 дней", "30 days", "30 hari"},
    {"7 дней", "7 days", "7 hari"},
    {"90 дней", "90 days", "90 hari"},
    {"Clipboard недоступен", "Clipboard unavailable", "Clipboard tidak tersedia"},
    {"Fake история про серийчик", "Fake streak story", "Story streak palsu"},
    {"FoTok JSON экспортирован файлом", "FoTok JSON exported as a file", "JSON FoTok diekspor sebagai file"},
    {"JSON для этого объекта недоступен", "JSON unavailable for this item", "JSON tidak tersedia untuk item ini"},
    {"JSON скопирован", "JSON copied", "JSON disalin"},
    {"JSON экспортирован", "JSON exported", "JSON diekspor"},
    {"Legacy preload через LIZIZ", "Legacy preload via LIZIZ", "Preload lama via LIZIZ"},
    {"Open вызван", "Open invoked", "Open dipanggil"},
    {"Preload вызван", "Preload invoked", "Preload dipanggil"},
    {"Preload запущен, open через ", "Preload started, opening in ", "Preload dimulai, membuka dalam "},
    {"RSS проверка запущена", "RSS check started", "Pemeriksaan RSS dimulai"},
    {"Reflect запущен в потоке", "Reflect running on thread", "Reflect berjalan di thread"},
    {"UID пустой", "UID is empty", "UID kosong"},
    {"UUID не найден", "UUID not found", "UUID tidak ditemukan"},
    {"UUID скопирован: ", "UUID copied: ", "UUID disalin: "},
    {"Аватарка", "Avatar", "Avatar"},
    {"Аватарка сохранена", "Avatar saved", "Avatar disimpan"},
    {"Архив удалённых сообщений очищен", "Deleted messages archive cleared", "Arsip pesan terhapus dibersihkan"},
    {"В инспекторе вьюшек нет доступа к буферу", "View inspector has no clipboard access", "Inspektur tampilan tidak punya akses clipboard"},
    {"Введи цвет в формате #RRGGBB", "Enter a color in #RRGGBB format", "Masukkan warna dalam format #RRGGBB"},
    {"Видео", "Video", "Video"},
    {"Видео скачано", "Video saved", "Video disimpan"},
    {"Воспроизведение голосового сообщения", "Playing voice message", "Memutar pesan suara"},
    {"Выберите качество", "Choose quality", "Pilih kualitas"},
    {"Голосовое сообщение", "Voice message", "Pesan suara"},
    {"Голосовое сообщение недоступно", "Voice message unavailable", "Pesan suara tidak tersedia"},
    {"Готовый MP4 со звуком", "Ready MP4 with audio", "MP4 siap dengan suara"},
    {"Запись", "Record", "Rekam"},
    {"Запись Camera2", "Camera2 recording", "Rekaman Camera2"},
    {"Запись прервана", "Recording interrupted", "Rekaman terputus"},
    {"Запустить", "Run", "Jalankan"},
    {"Звук скачан", "Sound saved", "Suara disimpan"},
    {"Звуковая дорожка", "Soundtrack", "Trek suara"},
    {"Идёт запись", "Recording", "Merekam"},
    {"Информация скопирована в буфер", "Info copied to clipboard", "Info disalin ke clipboard"},
    {"История", "Story", "Story"},
    {"История скачана", "Story saved", "Story disimpan"},
    {"Исходное качество", "Source quality", "Kualitas sumber"},
    {"Камера и видеокодер не предложили совместимый режим", "Camera and video encoder offered no compatible mode", "Kamera dan encoder video tidak menawarkan mode yang kompatibel"},
    {"Камера недоступна (", "Camera unavailable (", "Kamera tidak tersedia ("},
    {"Камера отклонила выбранный режим", "Camera rejected the selected mode", "Kamera menolak mode yang dipilih"},
    {"Навсегда", "Forever", "Selamanya"},
    {"Настройка онлайн-статуса недоступна", "Online status setting unavailable", "Pengaturan status online tidak tersedia"},
    {"Настройка статуса прочтения недоступна", "Read receipt setting unavailable", "Pengaturan tanda dibaca tidak tersedia"},
    {"Настройки RSS сохранены", "RSS settings saved", "Pengaturan RSS disimpan"},
    {"Не удалось изменить онлайн-статус", "Could not change online status", "Gagal mengubah status online"},
    {"Не удалось изменить статус прочтения", "Could not change read receipts", "Gagal mengubah tanda dibaca"},
    {"Не удалось найти аватарку", "Avatar not found", "Avatar tidak ditemukan"},
    {"Не удалось найти видео для скачивания", "No video found to download", "Tidak ada video untuk diunduh"},
    {"Не удалось найти видео истории", "Story video not found", "Video story tidak ditemukan"},
    {"Не удалось найти звуковую дорожку", "Soundtrack not found", "Trek suara tidak ditemukan"},
    {"Не удалось найти исходный файл стикера", "Sticker source file not found", "File sumber stiker tidak ditemukan"},
    {"Не удалось найти медиа истории", "Story media not found", "Media story tidak ditemukan"},
    {"Не удалось найти фото", "Photo not found", "Foto tidak ditemukan"},
    {"Не удалось определить текущий аккаунт", "Could not detect current account", "Gagal mendeteksi akun saat ini"},
    {"Не удалось открыть бета функции", "Could not open beta features", "Gagal membuka fitur beta"},
    {"Не удалось открыть вложение", "Could not open attachment", "Gagal membuka lampiran"},
    {"Не удалось открыть выбор иконки", "Could not open icon picker", "Gagal membuka pemilih ikon"},
    {"Не удалось открыть выбор иконок", "Could not open icon pack picker", "Gagal membuka pemilih paket ikon"},
    {"Не удалось открыть выбор качества", "Could not open quality picker", "Gagal membuka pemilih kualitas"},
    {"Не удалось открыть настройки приватности", "Could not open privacy settings", "Gagal membuka pengaturan privasi"},
    {"Не удалось открыть файл видео", "Could not open video file", "Gagal membuka file video"},
    {"Не удалось открыть фильтр комментариев", "Could not open comment filter", "Gagal membuka filter komentar"},
    {"Не удалось открыть цвета", "Could not open colors", "Gagal membuka warna"},
    {"Не удалось открыть экспорт JSON", "Could not open JSON export", "Gagal membuka ekspor JSON"},
    {"Не удалось скачать аватарку", "Could not download avatar", "Gagal mengunduh avatar"},
    {"Не удалось скачать видео", "Could not download video", "Gagal mengunduh video"},
    {"Не удалось скачать звук", "Could not download sound", "Gagal mengunduh suara"},
    {"Не удалось скачать или преобразовать стикер", "Could not download or convert sticker", "Gagal mengunduh atau mengonversi stiker"},
    {"Не удалось скачать историю", "Could not download story", "Gagal mengunduh story"},
    {"Не удалось скачать стикер", "Could not download sticker", "Gagal mengunduh stiker"},
    {"Не удалось скачать фото", "Could not download photo", "Gagal mengunduh foto"},
    {"Не удалось скопировать JSON", "Could not copy JSON", "Gagal menyalin JSON"},
    {"Не удалось сменить иконку", "Could not change app icon", "Gagal mengganti ikon aplikasi"},
    {"Не удалось создать видео", "Could not create video", "Gagal membuat video"},
    {"Не удалось сохранить JSON", "Could not save JSON", "Gagal menyimpan JSON"},
    {"Не удалось сохранить исходный онлайн-статус", "Could not restore original online status", "Gagal memulihkan status online asli"},
    {"Не удалось сохранить настройку набора текста", "Could not save typing status setting", "Gagal menyimpan pengaturan status mengetik"},
    {"Не удалось сохранить настройку просмотра историй", "Could not save story views setting", "Gagal menyimpan pengaturan tampilan story"},
    {"Не удалось сохранить настройку просмотра профилей", "Could not save profile views setting", "Gagal menyimpan pengaturan tampilan profil"},
    {"Не удалось экспортировать JSON", "Could not export JSON", "Gagal mengekspor JSON"},
    {"Область цвета сохранена", "Color scope saved", "Cakupan warna disimpan"},
    {"Онлайн-статус изменён, но настройку не удалось сохранить", "Online status changed, but the setting could not be saved", "Status online diubah, tetapi pengaturannya gagal disimpan"},
    {"Основная", "Back", "Belakang"},
    {"Остановить", "Stop", "Hentikan"},
    {"Ошибка видеозаписи (", "Recording error (", "Kesalahan perekaman ("},
    {"Ошибка получения логов", "Could not read logs", "Gagal membaca log"},
    {"Ошибка сохранения: ", "Save error: ", "Kesalahan menyimpan: "},
    {"Повторить", "Retry", "Coba lagi"},
    {"Поделиться JSON", "Share JSON", "Bagikan JSON"},
    {"Прямо открыть openVideoEdit", "Open openVideoEdit directly", "Buka openVideoEdit langsung"},
    {"Скачивание аватарки…", "Downloading avatar…", "Mengunduh avatar…"},
    {"Скачивание видео…", "Downloading video…", "Mengunduh video…"},
    {"Скачивание звука…", "Downloading sound…", "Mengunduh suara…"},
    {"Скачивание истории…", "Downloading story…", "Mengunduh story…"},
    {"Скачивание стикера…", "Downloading sticker…", "Mengunduh stiker…"},
    {"Скачивание фото…", "Downloading photo…", "Mengunduh foto…"},
    {"Скопировать JSON", "Copy JSON", "Salin JSON"},
    {"Сообщение · тип ", "Message · type ", "Pesan · tipe "},
    {"Сохранено в галерею", "Saved to gallery", "Disimpan ke galeri"},
    {"Сохранено фото: ", "Photos saved: ", "Foto disimpan: "},
    {"Статус изменён, но настройку не удалось сохранить", "Status changed, but the setting could not be saved", "Status diubah, tetapi pengaturannya gagal disimpan"},
    {"Стикер", "Sticker", "Stiker"},
    {"Стикер недоступен", "Sticker unavailable", "Stiker tidak tersedia"},
    {"Стикер сохранён как .", "Sticker saved as .", "Stiker disimpan sebagai ."},
    {"Требуется доступ к камере", "Camera permission required", "Izin kamera diperlukan"},
    {"Удалённый стикер", "Deleted sticker", "Stiker terhapus"},
    {"Фото", "Photo", "Foto"},
    {"Фото сохранено", "Photo saved", "Foto disimpan"},
    {"Фронтальная", "Front", "Depan"},
    {"Цвет сброшен", "Color reset", "Warna diatur ulang"},
    {"Цвет сохранен", "Color saved", "Warna disimpan"},
    {"Эфир", "LIVE", "LIVE"},
    {"Тема AMOLED*", "AMOLED theme*", "Tema AMOLED*"},
    {"Чистый чёрный фон и тёмная тема TikTok; нужен перезапуск TikTok", "Pure black background and TikTok's dark theme; requires restarting TikTok", "Latar hitam pekat dan tema gelap TikTok; perlu memulai ulang TikTok"},
    {"Скрыть кнопки справа", "Hide side buttons", "Sembunyikan tombol samping"},
    {"Аватар, лайк, комментарии, избранное и отправка", "Avatar, like, comment, favorite, and share", "Avatar, suka, komentar, favorit, dan bagikan"},
    {"Скрыть диск музыки", "Hide music disc", "Sembunyikan piringan musik"},
    {"Крутящийся диск звука справа внизу", "Rotating sound disc at the bottom right", "Piringan suara berputar di kanan bawah"},
    {"Скрыть автора и подпись", "Hide author and caption", "Sembunyikan penulis dan caption"},
    {"Имя автора, подпись, музыку и жанр поверх видео", "Author name, caption, music title, and genre over the video", "Nama penulis, caption, judul musik, dan genre di atas video"},
  };

  private static final String[][] RUSSIAN_TEXT = {
    {"Cancel", "Batal"},
    {"FoTok presets", "Preset FoTok"},
    {"HTTP/WS logcat", "Logcat HTTP/WS"},
    {"JSON payload", "Payload JSON"},
    {"Save", "Simpan"},
    {"URL, headers and payload in logcat", "URL, header, dan payload di logcat"},
    {"Automatic", "Otomatis"},
  };

  private FoTokLanguage() {}

  public static String[] options(Context context) {
    return new String[] {
      text(context, "Automatic"),
      "English",
      "Bahasa Indonesia"
    };
  }

  public static void init(Context context) {
    if (context == null) {
      return;
    }
    Context candidate = context.getApplicationContext();
    applicationContext = candidate == null ? context : candidate;
  }

  public static Context context() {
    return applicationContext;
  }

  public static void save(Context context, String language) {
    context
        .getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
        .edit()
        .putString(KEY_LANGUAGE, normalize(language))
        .apply();
  }

  public static String selected(Context context) {
    SharedPreferences preferences = context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE);
    return normalize(preferences.getString(KEY_LANGUAGE, AUTO));
  }

  public static int selectedIndex(Context context) {
    String selected = selected(context);
    if (ENGLISH.equals(selected)) {
      return 1;
    }
    if (INDONESIAN.equals(selected)) {
      return 2;
    }
    return 0;
  }

  public static String fromIndex(int index) {
    if (index == 1) {
      return ENGLISH;
    }
    if (index == 2) {
      return INDONESIAN;
    }
    return AUTO;
  }

  public static String summary(Context context) {
    String selected = selected(context);
    if (ENGLISH.equals(selected)) {
      return "English";
    }
    if (INDONESIAN.equals(selected)) {
      return "Bahasa Indonesia";
    }
    return text(context, "Automatic");
  }

  public static String text(Context context, String source) {
    if (source == null || source.isEmpty()) {
      return source;
    }
    String language = effective(context);
    if (ENGLISH.equals(language)) {
      return english(source);
    }
    return localized(source);
  }

  public static String text(String source) {
    Context context = applicationContext;
    return context == null ? source : text(context, source);
  }

  public static String code(Context context) {
    return effective(context);
  }

  private static String effective(Context context) {
    String selected = selected(context);
    if (!AUTO.equals(selected)) {
      return selected;
    }
    String detected = detectTikTokLanguage(context);
    if (INDONESIAN.equals(detected) || "in".equals(detected)) {
      return INDONESIAN;
    }
    return ENGLISH;
  }

  @SuppressWarnings("deprecation")
  private static String detectTikTokLanguage(Context context) {
    Configuration configuration = context.getResources().getConfiguration();
    Locale locale = null;
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
      if (!configuration.getLocales().isEmpty()) {
        locale = configuration.getLocales().get(0);
      }
    } else {
      locale = configuration.locale;
    }
    if (locale == null || locale.getLanguage() == null) {
      return ENGLISH;
    }
    return locale.getLanguage();
  }

  private static String normalize(String language) {
    if (ENGLISH.equals(language) || INDONESIAN.equals(language)) {
      return language;
    }
    return AUTO;
  }

  private static String translate(
      String[][] translations, String source, int sourceIndex, int translationIndex) {
    for (String[] translation : translations) {
      if (translation[sourceIndex].equals(source)) {
        return translation[translationIndex];
      }
    }
    return source;
  }

  private static String english(String source) {
    String translated = translate(ENGLISH_TEXT, source, 0, ENGLISH_TRANSLATION);
    if (!source.equals(translated)) {
      return translated;
    }
    if (source.startsWith("Активно: ")) {
      return "Active: " + source.substring("Активно: ".length());
    }
    if (source.startsWith("Сохранять как ")) {
      return "Save as " + source.substring("Сохранять как ".length());
    }
    return source;
  }

  private static String localized(String source) {
    String english = english(source);
    String translated = translate(ENGLISH_TEXT, english, ENGLISH_TRANSLATION, INDONESIAN_TRANSLATION);
    if (!english.equals(translated)) {
      return translated;
    }
    translated = translate(RUSSIAN_TEXT, english, 0, 1);
    if (!english.equals(translated)) {
      return translated;
    }
    if (english.startsWith("Active: ")) {
      String prefix = translate(
          ENGLISH_TEXT, "Active: ", ENGLISH_TRANSLATION, INDONESIAN_TRANSLATION);
      return prefix + english.substring("Active: ".length());
    }
    if (english.startsWith("Save as ")) {
      String prefix = translate(
          ENGLISH_TEXT, "Save as ", ENGLISH_TRANSLATION, INDONESIAN_TRANSLATION);
      return prefix + english.substring("Save as ".length());
    }
    return source;
  }
}
