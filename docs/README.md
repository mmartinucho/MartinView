# MartinView Documentation

> **Streaming Media Center com Interface Apple TV**  
> Baseado em Stremio Core (Rust) + React Frontend

---

## 📚 Índice

### Para Usuários
- [Guia de Instalação](user-guide/installation.md)
- [Adicionando Mídia Local](user-guide/adding-media.md)
- [Instalando Addons](user-guide/addons.md)
- [Resolução de Problemas](user-guide/troubleshooting.md)

### Para Desenvolvedores
- [Setup do Ambiente](development/setup.md)
- [Guia Rust](development/rust-guide.md)
- [Guia Frontend](development/frontend-guide.md)
- [Padrões de Código](development/coding-standards.md)

### Arquitetura
- [Visão Geral da Arquitetura](architecture/overview.md)
- [Integração com Stremio Core](architecture/stremio-core-integration.md)
- [Fluxo de Dados](architecture/data-flow.md)
- [Sistema de Addons](architecture/addon-system.md)

### API
- [REST API](api/rest-api.md)
- [WebSocket API](api/websocket-api.md)
- [Especificação de Addons](api/stremio-addon-spec.md)

---

## 🚀 Quick Start

```bash
# 1. Clone o repositório
git clone https://github.com/seu-usuario/martinview.git
cd martinview

# 2. Setup inicial
./scripts/setup-stremio-core.sh

# 3. Desenvolvimento
./scripts/dev.sh

# 4. Build de produção
./scripts/build-all.sh
```

---

## 🎯 Visão Geral do Projeto

MartinView é um media center completo que combina:
- **Backend Rust** usando stremio-core para máxima performance
- **Frontend React** com design inspirado na Apple TV
- **Mídia Local** integração nativa com seus discos
- **Addons Stremio** compatibilidade com todo ecossistema

### Stack Tecnológico

**Backend:**
- Rust (stable)
- stremio-core
- Actix-web/Axum
- SQLite
- TMDb API

**Frontend:**
- React 18+
- TypeScript
- Vite
- Framer Motion
- Stremio Core WASM

---

## 📖 Documentação por Categoria

### Arquitetura

A arquitetura do MartinView é dividida em camadas:

1. **Core Layer (Rust)**: stremio-core fornece a lógica de negócio
2. **Backend Layer (Rust)**: HTTP server, storage, addons locais
3. **Frontend Layer (React)**: UI/UX inspirado na Apple TV
4. **Data Layer**: SQLite para persistência, cache em memória

Para mais detalhes, veja [Visão Geral da Arquitetura](architecture/overview.md).

### Development Workflow

```mermaid
graph LR
    A[Stremio Core] --> B[Backend Rust]
    B --> C[REST/WebSocket API]
    C --> D[React Frontend]
    D --> E[Apple TV UI]
    B --> F[Local Media Addon]
    F --> G[File Scanner]
    G --> H[TMDb Metadata]
```

Veja o [Guia de Setup](development/setup.md) para começar.

### API Reference

- **REST API**: Endpoints para catalogs, metadata, library
- **WebSocket**: Real-time updates para progress, notifications
- **Addon Spec**: Compatível com [Stremio Addon SDK](https://github.com/Stremio/stremio-addon-sdk)

Documentação completa em [API](api/).

---

## 🤝 Contribuindo

Contribuições são bem-vindas! Veja nosso [Contributing Guide](development/contributing.md).

1. Fork o projeto
2. Crie uma branch para sua feature
3. Commit suas mudanças
4. Push para a branch
5. Abra um Pull Request

---

## 📝 Licença

Este projeto é licenciado sob a licença MIT - veja o arquivo [LICENSE](../LICENSE) para detalhes.

---

## 🙏 Agradecimentos

- **Stremio Team** pelo excelente stremio-core
- **Apple** pela inspiração de design
- **Comunidade Open Source** por todas as bibliotecas incríveis
