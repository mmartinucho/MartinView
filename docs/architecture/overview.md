# Visão Geral da Arquitetura - MartinView

## 🏗️ Arquitetura de Alto Nível

MartinView utiliza uma arquitetura em camadas baseada no Stremio, combinando Rust para o backend e React para o frontend.

```mermaid
graph TB
    subgraph "Frontend Layer"
        UI[React UI - Apple TV Style]
        WASM[Stremio Core WASM]
        Router[React Router]
    end
    
    subgraph "API Layer"
        REST[REST API]
        WS[WebSocket API]
        Static[Static File Server]
    end
    
    subgraph "Backend Layer"
        Server[HTTP Server - Actix/Axum]
        CoreRuntime[Stremio Core Runtime]
        AddonMgr[Addon Manager]
    end
    
    subgraph "Core Layer (Rust)"
        Core[Stremio Core]
        Models[Models - Context, Library, Catalog]
        Types[Types - MetaItem, Stream, Addon]
    end
    
    subgraph "Storage Layer"
        DB[(SQLite - Metadata)]
        FS[File System - Local Media]
        Cache[Cache - Thumbnails]
    end
    
    subgraph "External Services"
        TMDb[TMDb API]
        Addons[Stremio Addons]
        LocalMedia[Local Media Disks]
    end
    
    UI --> WASM
    UI --> REST
    UI --> WS
    WASM --> Core
    REST --> Server
    WS --> Server
    Server --> CoreRuntime
    CoreRuntime --> Core
    Server --> AddonMgr
    AddonMgr --> Core
    Core --> Models
    Models --> Types
    Server --> DB
    Server --> FS
    Server --> Cache
    AddonMgr --> TMDb
    AddonMgr --> Addons
    AddonMgr --> LocalMedia
```

---

## 📦 Componentes Principais

### 1. Stremio Core (Rust)

**Responsabilidades:**
- Gerenciamento de estado da aplicação
- Sistema de addons
- Models: Context, Library, CatalogFiltered, Detail, Player
- Types: MetaItem, Stream, Addon, Manifest

**Localização:** Submodule/Fork de `stremio-core`

**Interface:**
- Compilado para WASM para uso no frontend
- Biblioteca nativa para o backend

### 2. Backend Server (Rust)

**Responsabilidades:**
- HTTP server (Actix-web ou Axum)
- REST API endpoints
- WebSocket para real-time updates
- Serving de arquivos estáticos (frontend build)
- Proxy de streaming para mídia local
- Gerenciamento de sessões e autenticação

**Principais Módulos:**

```
src/
├── main.rs              # Entry point
├── lib.rs               # Shared library
├── api/
│   ├── rest.rs          # REST endpoints
│   ├── websocket.rs     # WebSocket handlers
│   └── streaming.rs     # Media streaming proxy
├── storage/
│   ├── database.rs      # SQLite wrapper
│   ├── cache.rs         # Cache layer
│   └── environment.rs   # Storage trait impl
├── addons/
│   ├── local_media.rs   # Local media scanner
│   ├── manager.rs       # Addon manager
│   └── metadata.rs      # TMDb integration
└── models/
    ├── settings.rs      # User settings
    └── library.rs       # Library management
```

### 3. Frontend (React + TypeScript)

**Responsabilidades:**
- UI/UX inspirado na Apple TV
- Integração com stremio-core WASM
- Navegação e routing
- Components reutilizáveis
- State management (local e do core)

**Estrutura:**

```
web/src/
├── index.tsx            # Entry point
├── App.tsx              # Main app component
├── routes/              # Route definitions
├── pages/
│   ├── Home.tsx
│   ├── Detail.tsx
│   ├── Library.tsx
│   ├── Player.tsx
│   └── Settings.tsx
├── components/
│   ├── Hero.tsx
│   ├── MediaCard.tsx
│   ├── CatalogRow.tsx
│   ├── Navigation.tsx
│   └── Player/
│       ├── VideoPlayer.tsx
│       └── Controls.tsx
├── services/
│   ├── stremio-bridge.ts  # WASM interface
│   ├── api-client.ts      # HTTP client
│   └── websocket.ts       # WS client
├── hooks/
│   ├── useStremioCore.ts
│   ├── useCatalog.ts
│   └── useLibrary.ts
└── styles/
    ├── apple-tv-theme.css
    ├── animations.css
    └── components/
```

### 4. Local Media Addon

**Responsabilidades:**
- Scanear discos locais para arquivos de mídia
- Identificar filmes/séries via filename parsing
- Buscar metadata no TMDb
- Gerar catalog de mídia local
- Servir streams de arquivos locais

**Fluxo:**

```mermaid
sequenceDiagram
    participant User
    participant Backend
    participant Scanner
    participant TMDb
    participant FileSystem
    
    User->>Backend: Configure media path
    Backend->>Scanner: Start scan
    Scanner->>FileSystem: List video files
    FileSystem-->>Scanner: Files list
    Scanner->>Scanner: Parse filenames
    Scanner->>TMDb: Search metadata
    TMDb-->>Scanner: Metadata
    Scanner->>Backend: Update catalog
    Backend->>User: Scan complete
```

---

## 🔄 Fluxo de Dados

### Discovery & Catalog

```mermaid
sequenceDiagram
    participant UI
    participant WASM
    participant Backend
    participant Addon
    
    UI->>WASM: Load catalog
    WASM->>WASM: Check cache
    alt Cache miss
        WASM->>Backend: GET /api/catalog/:type/:id
        Backend->>Addon: catalog_request()
        Addon-->>Backend: MetaPreview[]
        Backend-->>WASM: JSON response
        WASM->>WASM: Cache result
    end
    WASM-->>UI: Display catalog
```

### Playback

```mermaid
sequenceDiagram
    participant UI
    participant Backend
    participant LocalAddon
    participant FileSystem
    
    UI->>Backend: GET /api/stream/:type/:id
    Backend->>LocalAddon: stream_request()
    LocalAddon->>FileSystem: Check file exists
    FileSystem-->>LocalAddon: File path
    LocalAddon-->>Backend: Stream URL
    Backend-->>UI: Stream URL
    UI->>Backend: GET /stream/:file_id
    Backend->>FileSystem: Read file chunks
    FileSystem-->>Backend: Video data
    Backend-->>UI: Streaming response
```

---

## 🗄️ Modelo de Dados

### User Library

```rust
struct LibraryItem {
    id: String,
    type: Type,  // Movie, Series
    name: String,
    poster: Option<String>,
    state: LibraryItemState {
        watched: bool,
        times_watched: u32,
        video_id: Option<String>,
        overall_time_watched: u64,
        flagged_watched: u64,
    },
    behavior_hints: BehaviorHints,
}
```

### Meta Item

```rust
struct MetaItem {
    id: String,
    type: Type,
    name: String,
    poster: Option<String>,
    background: Option<String>,
    logo: Option<String>,
    description: Option<String>,
    release_info: Option<String>,
    runtime: Option<String>,
    released: Option<String>,
    videos: Vec<Video>,
    links: Vec<Link>,
}
```

### Addon Manifest

```rust
struct Manifest {
    id: String,
    version: String,
    name: String,
    description: String,
    logo: Option<String>,
    resources: Vec<String>,  // ["catalog", "meta", "stream"]
    types: Vec<String>,      // ["movie", "series"]
    catalogs: Vec<ManifestCatalog>,
    behavior_hints: BehaviorHints,
}
```

---

## 🔐 Segurança

### Autenticação
- Sessões baseadas em tokens JWT
- Storage seguro no backend
- HTTPS obrigatório em produção

### Autorização
- Controle de acesso a arquivos locais
- Validação de paths para prevenir directory traversal
- Rate limiting em API endpoints

### Streaming
- Validação de file paths
- Range request support para seeking
- CORS configurado corretamente

---

## ⚡ Performance

### Backend
- Async/await para todas operações I/O
- Connection pooling para SQLite
- Cache em memória para metadados frequentes
- Streaming chunked para arquivos grandes

### Frontend
- Code splitting por rota
- Lazy loading de componentes
- Image lazy loading e WebP
- WASM carregado assincronamente
- Service Worker para cache (opcional)

### Storage
- Índices otimizados no SQLite
- Thumbnails pré-gerados e cacheados
- Compressão de metadados JSON

---

## 🔧 Tecnologias Utilizadas

| Componente | Tecnologia | Justificativa |
|------------|------------|---------------|
| Core Logic | Rust (stremio-core) | Performance, type safety, WASM support |
| Backend Server | Actix-web/Axum | Async, alta performance |
| Database | SQLite | Embarcado, zero config, suficiente para um usuário |
| API Transport | REST + WebSocket | REST para queries, WS para real-time |
| Frontend Framework | React 18 | Componentes, hooks, grande ecossistema |
| Type System | TypeScript | Type safety, melhor DX |
| Build Tool | Vite | Fast HMR, otimização automática |
| Styling | CSS + Framer Motion | Controle total, animações suaves |
| Metadata API | TMDb | Completo, bem documentado |

---

## 📱 Deployment

### Docker Deployment

```yaml
# docker-compose.yml
services:
  martinview:
    build: .
    ports:
      - "8080:8080"
    volumes:
      - ./data:/app/data
      - /path/to/media:/media:ro
    environment:
      - RUST_LOG=info
      - DATABASE_PATH=/app/data/martinview.db
      - MEDIA_PATHS=/media
```

### Standalone Binary

```bash
# Build backend
cargo build --release

# Build frontend
cd web && pnpm build

# Run
./target/release/martinview --media-paths /path/to/media
```

---

## 🔮 Próximos Passos

Ver [implementation_plan.md](../implementation_plan.md) e [task.md](../task.md) para roadmap detalhado.
