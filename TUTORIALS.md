# Руководство пользователя Veldra Linux / User Tutorials

В этом руководстве собраны основные инструкции по настройке и повседневному использованию Veldra Linux после установки.

---

## 1. Управление пакетами и программами

Veldra Linux использует быстрый бинарный менеджер пакетов `vld` (а также прямой интерфейс `pacman`).

### Базовые команды

Обновление списка пакетов и всей системы:
```bash
sudo vld update
# или
sudo pacman -Syu
```

Поиск программы:
```bash
vld search telegram
# или
pacman -Ss telegram
```

Установка программы:
```bash
sudo vld install package_name
# или
sudo pacman -S package_name
```

Удаление программы:
```bash
sudo vld remove package_name
# или
sudo pacman -Rns package_name
```

Очистка кэша пакетов:
```bash
sudo pacman -Sc
```

---

## 2. Установка популярных приложений

Все популярные приложения доступны напрямую из официальных репозиториев.

### Браузеры
```bash
# Chromium
sudo pacman -S chromium

# Brave
sudo pacman -S brave-bin
```

### Мессенджеры и связь
```bash
# Telegram Desktop
sudo pacman -S telegram-desktop

# Discord
sudo pacman -S discord
```

### Разработка и редакторы
```bash
# Visual Studio Code
sudo pacman -S code

# Git и утилиты сборки
sudo pacman -S git base-devel gcc make cmake

# Языки программирования
sudo pacman -S python python-pip nodejs npm rust
```

### Мультимедиа и графика
```bash
# VLC плеер
sudo pacman -S vlc

# OBS Studio
sudo pacman -S obs-studio

# GIMP графический редактор
sudo pacman -S gimp
```

---

## 3. Настройка игр и Steam

В Veldra Linux 32-битный репозиторий `multilib` уже включен. Для запуска современных игр выполните:

### Установка Steam и Vulkan:
```bash
sudo pacman -S steam vulkan-icd-loader lib32-vulkan-icd-loader

# Драйверы Vulkan для вашей видеокарты:
# Для Intel:
sudo pacman -S vulkan-intel lib32-vulkan-intel

# Для AMD (Radeon):
sudo pacman -S vulkan-radeon lib32-vulkan-radeon

# Для NVIDIA:
sudo pacman -S nvidia-utils lib32-nvidia-utils
```

### Запуск Windows-игр через Wine и Proton:
1. Запустите Steam.
2. Откройте Настройки -> Compatibility (Совместимость).
3. Включите опцию "Enable Steam Play for all other titles" и выберите версию **Proton Experimental** или **Proton GE**.
4. Теперь любая игра из вашей библиотеки запускается в один клик.

---

## 4. Настройка нескольких мониторов в KDE Plasma 6

1. Откройте **Параметры системы** (System Settings).
2. Перейдите в раздел **Экран и мониторы** (Display Configuration).
3. В графической схеме:
   - Перетащите экраны мышью, чтобы расположить их так же, как они стоят на столе.
   - Выберите нужный дисплей и включите галочку **Основной экран (Primary Display)**.
   - Выберите максимальную частоту обновления (например, 144 Гц или 165 Гц).
   - При необходимости отключите ненужный монитор переключателем "Включен" (Enabled).
4. Нажмите **Применить** (Apply).

---

## 5. Подключение к Wi-Fi и сети

### Через графический интерфейс:
1. В правом нижнем углу панели задач нажмите на значок сети.
2. Выберите вашу Wi-Fi сеть, введите пароль и нажмите "Подключиться".

### Через консоль (nmcli):
```bash
# Показать список доступных сетей
nmcli dev wifi list

# Подключиться к сети
nmcli dev wifi connect "ИМЯ_СЕТИ" password "ПАРОЛЬ"
```

---

## 6. Проверка информации о системе (Fastfetch)

Чтобы посмотреть характеристики компьютера, потребление памяти и версию системы с фирменным логотипом Veldra, просто выполните в терминале:

```bash
fastfetch
```
