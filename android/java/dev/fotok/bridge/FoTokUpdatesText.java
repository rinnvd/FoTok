package dev.fotok.bridge;

import android.content.Context;

/** Small local vocabulary for update surfaces that are injected without Android resources. */
final class FoTokUpdatesText {
  private static final String[] KEYS = {
    "Обновления FoTok", "Канал обновлений", "Релиз", "Beta", "Действие при новой версии",
    "Уведомлять", "Обновлять автоматически", "Проверять вручную", "Только по безлимитной сети",
    "FoTok скачает небольшое обновление и установит его в фоне, если Android позволит.",
    "Включить уведомления", "Проверить сейчас", "Назад", "Отмена", "Обновлений нет",
    "Обновление готово", "Доступно обновление FoTok", "Пропустить версию", "Позже",
    "Установить", "Скачать", "Скачать полный APK", "Скачать полный APK?", "Полный APK", "Дельта",
    "Версия пропущена", "Вернуть обновление", "Обновление установлено", "Установка отменена",
    "Ожидаем ответ Android", "Откройте установщик Android", "Подтвердите установку FoTok",
    "Канал обновлений пока недоступен", "Не удалось проверить обновления",
    "Проверяем обновления…", "Скачиваем и проверяем APK…", "Загрузка отменена",
    "Не удалось скачать или проверить APK", "Разрешите установку обновлений в настройках Android",
    "Передаём APK установщику Android…", "Только что", "Уже установлена последняя версия",
    "Новых сборок нет", "Обновление FoTok готово", "Android не смог установить APK",
    "Android не смог открыть APK"
  };
  private static final String[][] VALUES = {
    {"FoTok updates", "Update channel", "Release", "Beta", "When a new version is found",
      "Notify me", "Update automatically", "Check manually", "Unmetered network only",
      "FoTok downloads a small update and installs it in the background when Android allows it.",
      "Enable notifications", "Check now", "Back", "Cancel", "No updates",
      "Update is ready", "FoTok update available", "Skip version", "Later",
      "Install", "Download", "Download full APK", "Download full APK?", "Full APK", "Delta",
      "Version skipped", "Show update", "Update installed", "Installation cancelled",
      "Waiting for Android", "Open Android installer", "Confirm FoTok installation",
      "Update channel is unavailable", "Could not check for updates",
      "Checking for updates…", "Downloading and verifying APK…", "Download cancelled",
      "Could not download or verify APK", "Allow update installation in Android settings",
      "Passing APK to Android installer…", "Just now", "Latest version is installed",
      "No new builds", "FoTok update is ready", "Android could not install the APK",
      "Android could not open the APK"
    },
    {
      "Pembaruan FoTok", "Saluran pembaruan", "Rilis", "Beta", "Tindakan saat ada versi baru",
      "Beri tahu saya", "Perbarui otomatis", "Periksa manual", "Hanya jaringan tanpa batas", "FoTok mengunduh pembaruan kecil dan memasangnya di latar belakang jika Android mengizinkan.",
      "Aktifkan notifikasi", "Periksa sekarang", "Kembali", "Batal", "Tidak ada pembaruan",
      "Pembaruan siap", "Pembaruan FoTok tersedia", "Lewati versi", "Nanti", "Pasang",
      "Unduh", "Unduh APK lengkap", "Unduh APK lengkap?", "APK lengkap", "Delta",
      "Versi dilewati", "Tampilkan pembaruan", "Pembaruan terpasang", "Pemasangan dibatalkan", "Menunggu Android",
      "Buka penginstal Android", "Konfirmasi pemasangan FoTok", "Saluran pembaruan belum tersedia", "Tidak dapat memeriksa pembaruan", "Memeriksa pembaruan…",
      "Mengunduh dan memverifikasi APK…", "Pengunduhan dibatalkan", "Tidak dapat mengunduh atau memverifikasi APK", "Izinkan pemasangan pembaruan di pengaturan Android", "Meneruskan APK ke penginstal Android…",
      "Baru saja", "Versi terbaru sudah terpasang", "Tidak ada build baru", "Pembaruan FoTok siap", "Android tidak dapat memasang APK",
      "Android tidak dapat membuka APK"
    }
  };

  private FoTokUpdatesText() {}

  static String text(Context context, String source) {
    int index = -1;
    for (int i = 0; i < KEYS.length; i++) {
      if (KEYS[i].equals(source)) {
        index = i;
        break;
      }
    }
    if (index < 0) {
      return source;
    }
    String language = FoTokLanguage.code(context);
    return FoTokLanguage.INDONESIAN.equals(language) ? VALUES[1][index] : VALUES[0][index];
  }
}
