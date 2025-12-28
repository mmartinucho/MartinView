# API REST - MartinView

## 🌐 Base URL

```
http://localhost:8080/api
```

Todas as rotas são prefixadas com `/api`.

---

## 📋 Endpoints

### Health Check

#### `GET /health`

Verifica se o servidor está funcionando.

**Response:**
```json
{
  "status": "ok",
  "version": "0.1.0",
  "uptime_seconds": 12345
}
```

---

### Catalog

#### `GET /catalog/:type/:id`

Retorna lista de itens de mídia.

**Parameters:**
- `type`: `movie` | `series` | `tv`
- `id`: Catalog ID (ex: `local`, `tmdb.popular`, `genres.action`)

**Query Parameters:**
- `skip`: Número de itens para pular (paginação)
- `genre`: Filtrar por gênero

**Response:**
```json
{
  "metas": [
    {
      "id": "tt0111161",
      "type": "movie",
      "name": "The Shawshank Redemption",
      "poster": "https://image.tmdb.org/...",
      "posterShape": "poster",
      "background": "https://image.tmdb.org/...",
      "logo": "https://image.tmdb.org/...",
      "description": "Two imprisoned men bond over...",
      "releaseInfo": "1994",
      "imdbRating": "9.3"
    }
  ]
}
```

**Example:**
```bash
curl http://localhost:8080/api/catalog/movie/local
curl http://localhost:8080/api/catalog/series/local?skip=20
```

---

### Meta (Metadata)

#### `GET /meta/:type/:id`

Retorna metadados detalhados de um item.

**Parameters:**
- `type`: `movie` | `series`
- `id`: IMDb ID ou ID interno

**Response:**
```json
{
  "meta": {
    "id": "tt0111161",
    "type": "movie",
    "name": "The Shawshank Redemption",
    "description": "Two imprisoned men bond over a number of years...",
    "releaseInfo": "1994",
    "runtime": "142 min",
    "released": "1994-09-23T00:00:00.000Z",
    "poster": "https://...",
    "background": "https://...",
    "logo": "https://...",
    "genres": ["Drama", "Crime"],
    "cast": ["Tim Robbins", "Morgan Freeman"],
    "director": ["Frank Darabont"],
    "imdbRating": "9.3",
    "videos": [
      {
        "id": "video1",
        "title": "The Shawshank Redemption",
        "thumbnail": "https://...",
        "released": "1994-09-23T00:00:00.000Z",
        "streams": []
      }
    ],
    "links": [
      {
        "name": "IMDb",
        "category": "imdb",
        "url": "https://www.imdb.com/title/tt0111161/"
      }
    ]
  }
}
```

**Para Séries:**
```json
{
  "meta": {
    "id": "tt0903747",
    "type": "series",
    "name": "Breaking Bad",
    "videos": [
      {
        "id": "tt0903747:1:1",
        "title": "Pilot",
        "season": 1,
        "episode": 1,
        "released": "2008-01-20T00:00:00.000Z",
        "thumbnail": "https://...",
        "overview": "High school chemistry teacher..."
      }
    ]
  }
}
```

---

### Stream

#### `GET /stream/:type/:id`

Retorna URLs de streaming para um vídeo.

**Parameters:**
- `type`: `movie` | `series`
- `id`: Para filmes: `tt0111161`, para séries: `tt0903747:1:1`

**Response:**
```json
{
  "streams": [
    {
      "name": "Local - 1080p",
      "description": "Full HD",
      "url": "http://localhost:8080/stream/local/abc123.mkv",
      "behaviorHints": {
        "notWebReady": false,
        "bingeGroup": "local"
      }
    }
  ]
}
```

**Example:**
```bash
# Filme
curl http://localhost:8080/api/stream/movie/tt0111161

# Série (Season 1, Episode 1)
curl http://localhost:8080/api/stream/series/tt0903747:1:1
```

---

### Library

#### `GET /library`

Retorna biblioteca do usuário.

**Query Parameters:**
- `type`: Filtrar por tipo (`movie`, `series`, `all`)
- `sort`: Ordenação (`recent`, `name`, `rating`)

**Response:**
```json
{
  "items": [
    {
      "id": "tt0111161",
      "type": "movie",
      "name": "The Shawshank Redemption",
      "poster": "https://...",
      "state": {
        "watched": true,
        "timesWatched": 3,
        "lastWatched": "2024-01-15T20:30:00.000Z",
        "overallTimeWatched": 7560
      }
    }
  ]
}
```

#### `POST /library`

Adiciona item à biblioteca.

**Body:**
```json
{
  "id": "tt0111161",
  "type": "movie"
}
```

**Response:**
```json
{
  "success": true
}
```

#### `DELETE /library/:type/:id`

Remove item da biblioteca.

**Response:**
```json
{
  "success": true
}
```

---

### Continue Watching

#### `GET /library/continue-watching`

Retorna itens para continuar assistindo.

**Response:**
```json
{
  "items": [
    {
      "id": "tt0903747:1:5",
      "type": "series",
      "name": "Breaking Bad",
      "episode": {
        "season": 1,
        "episode": 5,
        "title": "Gray Matter"
      },
      "poster": "https://...",
      "progress": {
        "position": 1234,
        "duration": 2880,
        "percentage": 42.8
      },
      "lastWatched": "2024-01-15T22:15:00.000Z"
    }
  ]
}
```

---

### Settings

#### `GET /settings`

Retorna configurações do usuário.

**Response:**
```json
{
  "language": "pt-BR",
  "subtitle_language": "pt-BR",
  "subtitle_size": 100,
  "playback_auto_next": true,
  "playback_auto_next_countdown": 5,
  "theme": "dark",
  "media_paths": [
    "/media/movies",
    "/media/series"
  ]
}
```

#### `PUT /settings`

Atualiza configurações.

**Body:**
```json
{
  "language": "en-US",
  "playback_auto_next": false
}
```

**Response:**
```json
{
  "success": true
}
```

---

### Addons

#### `GET /addons`

Lista addons instalados.

**Response:**
```json
{
  "addons": [
    {
      "manifest": {
        "id": "local-media",
        "version": "1.0.0",
        "name": "Local Media",
        "description": "Access your local media files",
        "logo": "https://...",
        "resources": ["catalog", "meta", "stream"],
        "types": ["movie", "series"],
        "catalogs": [
          {
            "type": "movie",
            "id": "local",
            "name": "Local Movies"
          }
        ]
      },
      "transport_url": "http://localhost:8080/addons/local-media",
      "enabled": true
    }
  ]
}
```

#### `POST /addons`

Instala um addon.

**Body:**
```json
{
  "transport_url": "https://example.com/manifest.json"
}
```

**Response:**
```json
{
  "success": true,
  "addon": {
    "manifest": { /* ... */ }
  }
}
```

#### `DELETE /addons/:id`

Remove um addon.

**Response:**
```json
{
  "success": true
}
```

---

### Search

#### `GET /search`

Busca mídia.

**Query Parameters:**
- `q`: Query de busca
- `type`: Filtrar por tipo (opcional)

**Response:**
```json
{
  "results": [
    {
      "id": "tt0111161",
      "type": "movie",
      "name": "The Shawshank Redemption",
      "poster": "https://...",
      "releaseInfo": "1994"
    }
  ]
}
```

---

### Media Scanning

#### `POST /scan`

Inicia scan de mídia.

**Body:**
```json
{
  "paths": ["/media/movies"],
  "force": false
}
```

**Response:**
```json
{
  "job_id": "scan-123456",
  "status": "started"
}
```

#### `GET /scan/:job_id`

Verifica status do scan.

**Response:**
```json
{
  "job_id": "scan-123456",
  "status": "running",
  "progress": {
    "current": 150,
    "total": 500,
    "percentage": 30
  },
  "started_at": "2024-01-15T10:00:00.000Z",
  "estimated_completion": "2024-01-15T10:15:00.000Z"
}
```

---

## 🔒 Autenticação

**Em desenvolvimento:** Auth será adicionado em versões futuras.

Para proteger a API agora, use reverse proxy com autenticação:

```nginx
# Nginx example
location /api {
    auth_basic "MartinView";
    auth_basic_user_file /etc/nginx/.htpasswd;
    proxy_pass http://localhost:8080;
}
```

---

## 🚨 Error Responses

Todos os erros seguem este formato:

```json
{
  "error": {
    "code": "NOT_FOUND",
    "message": "Media item not found",
    "details": {
      "id": "tt9999999"
    }
  }
}
```

**Error Codes:**
- `BAD_REQUEST` (400) - Requisição inválida
- `NOT_FOUND` (404) - Recurso não encontrado
- `INTERNAL_ERROR` (500) - Erro interno do servidor
- `SERVICE_UNAVAILABLE` (503) - Serviço temporariamente indisponível

---

## 📊 Rate Limiting

- Máximo de **100 requisições por minuto** por IP
- Headers de resposta:
  ```
  X-RateLimit-Limit: 100
  X-RateLimit-Remaining: 87
  X-RateLimit-Reset: 1642262400
  ```

---

## 🧪 Exemplos Completos

### JavaScript/TypeScript

```typescript
// API Client
class MartinViewAPI {
  constructor(private baseUrl: string = 'http://localhost:8080/api') {}

  async getCatalog(type: string, id: string) {
    const res = await fetch(`${this.baseUrl}/catalog/${type}/${id}`);
    return res.json();
  }

  async getMeta(type: string, id: string) {
    const res = await fetch(`${this.baseUrl}/meta/${type}/${id}`);
    return res.json();
  }

  async addToLibrary(type: string, id: string) {
    await fetch(`${this.baseUrl}/library`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ type, id })
    });
  }
}
```

### Python

```python
import requests

class MartinViewAPI:
    def __init__(self, base_url='http://localhost:8080/api'):
        self.base_url = base_url
    
    def get_catalog(self, type, id):
        r = requests.get(f'{self.base_url}/catalog/{type}/{id}')
        return r.json()
    
    def get_meta(self, type, id):
        r = requests.get(f'{self.base_url}/meta/{type}/{id}')
        return r.json()
    
    def add_to_library(self, type, id):
        r = requests.post(
            f'{self.base_url}/library',
            json={'type': type, 'id': id}
        )
        return r.json()
```

---

**Veja também:**
- [WebSocket API](websocket-api.md) - Para real-time updates
- [Stremio Addon Spec](stremio-addon-spec.md) - Para criar addons
