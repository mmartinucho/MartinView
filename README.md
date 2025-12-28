# MartinView 🎬

> **Streaming Media Center com Interface Apple TV**  
> Powered by Stremio Core (Rust) + React

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/react-18+-61dafb.svg)](https://reactjs.org/)

---

## ✨ Features

- 🎨 **Interface Apple TV** - Design moderno e intuitivo inspirado na Apple TV
- 🦀 **Rust Backend** - Performance e segurança com Stremio Core
- 📁 **Mídia Local** - Acesse seus filmes e séries de discos locais
- 🔌 **Addons Stremio** - Compatível com todo ecossistema de addons
- 🎯 **Smart Metadata** - Busca automática de informações via TMDb
- 📱 **Responsive** - Funciona em desktop, tablet, mobile e TV
- 🚀 **Performance** - Carregamento rápido e streaming otimizado

---

## 🖼️ Screenshots

> Em breve - UI ainda em desenvolvimento

---

## 🚀 Quick Start

### Docker (Recomendado)

```bash
# 1. Download docker-compose.yml
curl -o docker-compose.yml https://raw.githubusercontent.com/seu-usuario/martinview/main/docker-compose.yml

# 2. Configure suas pastas de mídia no docker-compose.yml
nano docker-compose.yml

# 3. Inicie
docker-compose up -d

# 4. Acesse http://localhost:8080
```

### Outras opções

Ver [Guia de Instalação](docs/user-guide/installation.md) para:
- Binary pré-compilado
- Build from source
- Configuração detalhada

---

## 📚 Documentação

### Para Usuários
- [📦 Instalação](docs/user-guide/installation.md)
- [📁 Adicionando Mídia](docs/user-guide/adding-media.md)
- [🔌 Instalando Addons](docs/user-guide/addons.md)
- [🔧 Troubleshooting](docs/user-guide/troubleshooting.md)

### Para Desenvolvedores
- [🛠️ Setup do Ambiente](docs/development/setup.md)
- [🦀 Guia Rust](docs/development/rust-guide.md)
- [⚛️ Guia Frontend](docs/development/frontend-guide.md)
- [📝 Coding Standards](docs/development/coding-standards.md)

### Arquitetura
- [🏗️ Visão Geral](docs/architecture/overview.md)
- [🔗 Integração Stremio](docs/architecture/stremio-core-integration.md)
- [🔄 Fluxo de Dados](docs/architecture/data-flow.md)
- [🔌 Sistema de Addons](docs/architecture/addon-system.md)

### API
- [🌐 REST API](docs/api/rest-api.md)
- [⚡ WebSocket API](docs/api/websocket-api.md)
- [📖 Addon Specification](docs/api/stremio-addon-spec.md)

---

## 🛠️ Stack Tecnológico

| Componente | Tecnologia | Por quê? |
|------------|------------|----------|
| **Core** | Rust (Stremio Core) | Performance, segurança, WASM |
| **Backend** | Actix-web/Axum | Async, alta performance |
| **Database** | SQLite | Embarcado, zero config |
| **Frontend** | React 18 + TypeScript | Componentes, type safety |
| **Build** | Vite | Fast HMR, otimização |
| **Styling** | CSS + Framer Motion | Controle total, animações |
| **Metadata** | TMDb API | Database completo de filmes |

---

## 🗺️ Roadmap

### ✅ Fase 1: Foundation (Em Andamento)
- [x] Plano de implementação
- [x] Estrutura de documentação
- [ ] Setup Rust workspace
- [ ] Integração stremio-core
- [ ] Backend API básico
- [ ] Frontend básico

### 🚧 Fase 2: Core Features (Próximo)
- [ ] Scanner de mídia local
- [ ] Integração TMDb
- [ ] Sistema de library
- [ ] Player de vídeo
- [ ] UI Apple TV completa

### 📅 Fase 3: Advanced (Futuro)
- [ ] Sistema de addons completo
- [ ] Subtitle support
- [ ] Multi-user profiles
- [ ] Mobile app (React Native)
- [ ] Desktop app (Tauri)
- [ ] Chromecast support

Ver [Tasks](docs/tasks.md) para detalhes completos.

---

## 🤝 Contribuindo

Contribuições são muito bem-vindas! 

1. Fork o projeto
2. Crie uma branch (`git checkout -b feature/amazing`)
3. Commit suas mudanças (`git commit -m 'feat: add amazing feature'`)
4. Push para a branch (`git push origin feature/amazing`)
5. Abra um Pull Request

Ver [Contributing Guide](docs/development/contributing.md) para mais detalhes.

---

## 📋 Requisitos

### Usuário Final
- Docker 20.10+ (método recomendado)
- OU: Linux/macOS/Windows com binário correspondente

### Desenvolvimento
- Rust 1.70+
- Node.js 18+
- pnpm 8+
- 2GB RAM mínimo

---

## 🔒 Licença

Este projeto é licenciado sob a [MIT License](LICENSE).

---

## 🙏 Agradecimentos

- **[Stremio Team](https://github.com/Stremio)** - Pelo excelente stremio-core
- **[TMDb](https://www.themoviedb.org/)** - Por fornecer API de metadados
- **Apple** - Pela inspiração de design da Apple TV
- **Rust Community** - Pelas bibliotecas incríveis
- **Você** - Por usar e/ou contribuir! ❤️

---

## 📞 Suporte

- 🐛 [GitHub Issues](https://github.com/seu-usuario/martinview/issues)
- 💬 [Discussions](https://github.com/seu-usuario/martinview/discussions)
- 📧 Email: support@martinview.com

---

## ⭐ Star History

Se você gostou do projeto, considere dar uma ⭐!

---

<div align="center">
  
**Made with ❤️ and 🦀 Rust**

[Website](https://martinview.com) • [Documentation](docs/) • [Changelog](CHANGELOG.md)

</div>
# MartinView
