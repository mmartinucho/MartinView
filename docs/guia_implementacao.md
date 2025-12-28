# MartinView - Guia de Implementação

> Este documento descreve o plano de implementação detalhado para o MartinView, um media center baseado no Stremio com interface Apple TV.

## Visão Geral

MartinView combina o **stremio-core** (Rust) para lógica de negócio com uma interface web moderna inspirada na Apple TV. O projeto utiliza discos de mídia locais e mantém compatibilidade com addons do Stremio.

## Decisões Arquiteturais Importantes

> [!IMPORTANT]
> **Arquitetura**: O projeto utiliza `stremio-core` como base.
> **Mídia Local**: Discos organizados em formato "Plex-style".

---

## Estrutura do Projeto

### 📦 Backend (Rust)
- **Local**: `/backend`
- **Técnicas**: Actix-web, SQLite, TMDb
- **Integração**: Stremio Core (como dependência/submodule)
- **Features**:
  - Scanning de mídia local
  - API REST e WebSocket
  - Autenticação básica

### 🎨 Frontend (React)
- **Local**: `/web` (ou `/frontend` antigo a ser removido)
- **Estilo**: Apple TV (Glassmorphism, Parallax)
- **Stack**: Vite, React 18, TypeScript, Framer Motion
- **Comunicação**: WASM bridge com Stremio Core

---

## Plano de Implementação Detalhado

### Fase 1: Setup & Infraestrutura (✅ Concluído)
- [x] Configurar ambiente Rust (1.92+) e Node.js
- [x] Clonar stremio-core
- [x] Criar estrutura do workspace Cargo
- [x] Implementar servidor backend básico
- [x] Configurar acesso WSL2 (se aplicável)
- [x] Criar documentação inicial

### Fase 2: Storage & Scanner (🚧 Em Progresso)
1. **Banco de Dados**:
   - Schema SQLite para `library`, `media_files`, `settings`
   - Migrations system (sqlx)
2. **Scanner de Arquivos**:
   - Caminhar pelos diretórios configurados
   - Identificar arquivos de vídeo
   - Parsear nomes (Temporada/Episódio/Ano)
3. **Metadados (TMDb)**:
   - Buscar informações de filmes/séries
   - Cachear resultados no banco

### Fase 3: Frontend Foundation
1. **Setup React**:
   - Vite + TypeScript
   - Configurar Stremio Core WASM
2. **Design System**:
   - Variáveis CSS (Cores, Fontes SF Pro)
   - Componentes base (Card, Button, Grid)
   - Animações (Framer Motion)
3. **Integração Básica**:
   - Conectar com backend API
   - Exibir lista simples de mídia

### Fase 4: Core Features UI
1. **Hero Section**: Carrossel estilo Apple TV
2. **Catalog Rows**: Listas horizontais de filmes/séries
3. **Player de Vídeo**:
   - Custom controls
   - Legendas
   - Resume playback
4. **Páginas**:
   - Home, Library, Details, Player, Settings

### Fase 5: Features Avançadas
- Sistema de Addons completo
- Busca global
- Legendas automáticas (OpenSubtitles)
- Otimizações de performance

---

## Verificação e Testes

### Automatizados
```bash
# Backend Rust
cargo test --workspace
cargo clippy

# Frontend
pnpm test
```

### Manual
1. **Scanning**: Verificar se todos os arquivos locais aparecem corretamente.
2. **Playback**: Tocar um filme e uma série, testar legendas.
3. **UI**: Navegar usando teclado (simulando controle remoto).
4. **Addons**: Instalar um addon público e testar.

---

## Guia de Desenvolvimento

### Rodar localmente
```bash
./scripts/dev.sh
```

### Build para Produção
```bash
./scripts/build-all.sh
```

---

Para mais detalhes técnicos, consulte a documentação em `docs/`.
