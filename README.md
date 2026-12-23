# Rust REST API

REST API на языке Rust с использованием PostgreSQL в качестве базы данных. Проект построен по принципам чистой архитектуры с разделением на модули: конфигурация, маршруты, хендлеры, сервисы, репозитории, модели, ошибки и база данных.

## Технологический стек

- **Rust** (Edition 2024)
- **Axum** — HTTP-фреймворк
- **Tokio** — асинхронный runtime
- **PostgreSQL** — база данных
- **SQLx** — асинхронный доступ к PostgreSQL, миграции
- **Serde** — сериализация/десериализация JSON
- **Utoipa** — генерация OpenAPI документации
- **Utoipa Swagger UI** — интерфейс Swagger UI
- **Docker / Docker Compose** — контейнеризация

## Структура проекта

```
api_rust/
├── src/
│   ├── main.rs              # Точка входа приложения
│   ├── config/              # Конфигурация и переменные окружения
│   ├── database/            # Инициализация пула подключений
│   ├── errors/              # Централизованная обработка ошибок
│   ├── handlers/            # HTTP-хендлеры
│   ├── middleware/          # Middleware (заготовка)
│   ├── models/              # Модели данных и схемы
│   ├── repositories/        # Доступ к базе данных
│   ├── routes/              # Определение маршрутов
│   └── services/            # Бизнес-логика
├── migrations/              # SQL-миграции
├── .env.example             # Шаблон переменных окружения
├── .gitignore
├── .dockerignore
├── Dockerfile
├── docker-compose.yml
└── Cargo.toml
```

## Предварительные требования

- [Rust](https://www.rust-lang.org/tools/install) (рекомендуется последняя стабильная версия)
- [PostgreSQL](https://www.postgresql.org/download/) (версия 14+)
- [Docker](https://www.docker.com/) и [Docker Compose](https://docs.docker.com/compose/) (опционально, для запуска в контейнерах)

## Быстрый старт (локально)

### 1. Клонирование и настройка

```bash
git clone https://github.com/sxbzqx/todo.git
cd api_rust
```

### 2. Настройка переменных окружения

Скопируйте шаблон и отредактируйте под свою БД:

```bash
cp .env.example .env
```

Откройте `.env` и укажите свои параметры:

```env
DATABASE_URL=postgres://postgres:password@localhost:5432/rust_api
SERVER_PORT=3000
RUST_LOG=info
```

### 3. Создание базы данных

```sql
CREATE DATABASE rust_api;
```

### 4. Запуск приложения

```bash
cargo run
```

Миграции применятся автоматически при запуске. API будет доступно по адресу `http://localhost:3000`.

## Запуск через Docker

```bash
docker-compose up -d
```

Команда поднимет два сервиса:
- **api** — Rust-бэкенд на порту `3000`
- **postgres** — PostgreSQL на порту `5432`

База данных создаётся автоматически при первом запуске. Данные сохраняются в Docker volume `postgres_data`.

Остановка:

```bash
docker-compose down
```

Остановка с удалением данных:

```bash
docker-compose down -v
```

## API Endpoints

Базовый URL: `http://localhost:3000`

### Задачи (Tasks)

| Метод | Путь | Описание |
|-------|------|----------|
| `GET` | `/tasks` | Получить список всех задач |
| `GET` | `/tasks/{id}` | Получить задачу по ID |
| `POST` | `/tasks` | Создать новую задачу |
| `PUT` | `/tasks/{id}` | Обновить задачу |
| `DELETE` | `/tasks/{id}` | Удалить задачу |

### Примеры запросов

**Создание задачи:**
```bash
curl -X POST http://localhost:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "Купить молоко"}'
```

**Получение списка задач:**
```bash
curl http://localhost:3000/tasks
```

**Обновление задачи:**
```bash
curl -X PUT http://localhost:3000/tasks/1 \
  -H "Content-Type: application/json" \
  -d '{"title": "Купить хлеб", "completed": true}'
```

**Удаление задачи:**
```bash
curl -X DELETE http://localhost:3000/tasks/1
```

### Документация API

- **Swagger UI:** `http://localhost:3000/swagger-ui`
- **OpenAPI JSON:** `http://localhost:3000/api-docs/openapi.json`

## Модели данных

### Task

```json
{
  "id": 1,
  "title": "Купить молоко",
  "completed": false
}
```

### CreateTaskRequest

```json
{
  "title": "Купить молоко"
}
```

### UpdateTaskRequest

```json
{
  "title": "Купить хлеб",
  "completed": true
}
```

Все поля в `UpdateTaskRequest` опциональны.

## Миграции

Миграции находятся в директории `migrations/` и управляются через SQLx. При запуске приложения миграции применяются автоматически.

Структура миграции:

```
migrations/
└── 20240101000001_create_tasks_table/
    ├── up.sql
    └── down.sql
```

## Разработка

### Проверка компиляции

```bash
cargo check
```

### Сборка

```bash
cargo build
```

### Запуск тестов

```bash
cargo test
```

### Форматирование кода

```bash
cargo fmt
```

### Линтинг

```bash
cargo clippy
```

## Переменные окружения

| Переменная | Описание | Значение по умолчанию |
|------------|----------|----------------------|
| `DATABASE_URL` | Строка подключения к PostgreSQL | — (обязательно) |
| `SERVER_PORT` | Порт HTTP-сервера | `3000` |
| `RUST_LOG` | Уровень логирования | `info` |

## Лицензия

Проект распространяется под лицензией MIT.