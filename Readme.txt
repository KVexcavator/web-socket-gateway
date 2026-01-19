Web Socked Gateway это микросервис для транспорта событий из sub/pub Redis в уведомления подпискиков по WebSocket
===
ws-gateway — stateless WS-сервер, который:
- аутентифицирует пользователя
- принимает подписки (chat_id + chat_type)
- слушает Redis Pub/Sub
- уведомляет только нужных клиентов
- не хранит сообщения
- не является source of truth
===
На данном этапе уведомляет:
- обновление чата с автором стрима(в процессе разработки)
- обновление ленты коментаривев отдельного стрима(планируется к разработке)
- обновление ленты коментаривев отдельного тура (планируется к разработке)
===
Redis как event bus (Pub/Sub) PUBLISH chat_events {...}
- ничего не сохраняется
- сообщение живёт миллисекунды
- если никто не слушал - оно пропало
- не нужно чистить
- это именно уведомление
Redis — это шина событий между Django и ws-gateway.:
```
Flutter / Web
      │
      │  WebSocket
      ▼
┌──────────────┐
│  ws-gateway  │  ← Rust / Axum
│ (держит WS)  │
└──────┬───────┘
       │
       │ Redis Pub/Sub (или Streams)
       ▼
┌──────────────┐
│    Redis     │
└──────┬───────┘
       │
       │ bump / publish
       ▼
┌──────────────┐
│   Django     │
│ (REST + DB) │
└──────────────┘
```
А если ws-gateway был выключен?
- Django опубликовал событие
- ws-gateway был рестартнут
- никто не получил событие
дальше, клиент всё равно:
- при reconnect
- при poll
- при открытии чата
дернёт Django и получит актуальные данные
Поэтому:
данные — в PostgreSQL
истина — в Django
WS — best-effort уведомление
===
### Проверка ws соединения в dev режиме
1. Установить wscat
```bash
npm install -g wscat
```
2. Запуттиь компосу локально и просмотр логов для ws-gateway
```
# run all compose
docker compose -f ops/compose/docker-compose.dev.yml up
# run ws-gateway logs in different terminal
docker compose -f ops/compose/docker-compose.dev.yml logs -f ws-gateway
... redis listener started
```
3. в деве получить текен см video-recorder/tests/curl.md руками:
```
curl -X POST \
  'http://localhost:8000/public/api/mobile/v0/auth/sign-in/' \
  -H 'accept: application/json' \
  -H 'Content-Type: application/json' \
  -d '{
    "username": "johndoe",
    "password": "supersecret"
}'
```
4. Подключаемся к ws-gateway через WebSocket и подписываемся
```bash
wscat -c "ws://localhost:9030/ws?token=PASTE_JWT_HERE"
# например
wscat -c "ws://localhost:9030/ws?token=eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJpc3MiOiJQdWJsaWNTc2lLZXkiLCJleHAiOjE3NjgyMDkxNjIsImlhdCI6MTc2ODIwNzM2Miwic3ViIjoiNjkwMmU5YzktNjYyOS00MjQxLWEyMDgtNWQxNDkzMDZmNDc5IiwidXNlcm5hbWUiOiJqb2huZG9lIn0.ui6a2biroi5oL6YzwAm_4UYHMI5da5UvgCdZOsFT1bk"
# подписываемя на событие
> {"action":"subscribe","observable_name":"author_stream_chat","observable_id":"123"}
```
5. Открываем ещё одно окно терминала и подключаемся к Redis:
```bash
docker compose -f ops/compose/docker-compose.dev.yml exec redis redis-cli
```
6. Публикуем событие в Redis, которое должен поймать ws-gateway:
```bash
PUBLISH updates '{"observable_name":"author_stream_chat","observable_id":"123"}'
```
В терминале с wscat должно быть:
```json
{"observable_name":"author_stream_chat","observable_id":"123"}
```
* Если появилось - значит подписка и Redis-пуш работают.
7. Дополнительно проверить unsubscribe:
```json
{"action":"unsubscribe","observable_name":"author_stream_chat","observable_id":"123"}
```
* После этого Redis-уведомления уже не будут приходить на этого пользователя.
===