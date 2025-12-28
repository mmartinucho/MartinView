# Setup do Ambiente de Desenvolvimento

## 📋 Pré-requisitos

### Sistema Operacional
- Linux (recomendado) ou macOS
- Windows via WSL2

### Ferramentas Necessárias

#### 1. Rust
```bash
# Instalar rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Adicionar target WASM
rustup target add wasm32-unknown-unknown

# Instalar ferramentas úteis
cargo install cargo-watch
cargo install wasm-pack
```

#### 2. Node.js & pnpm
```bash
# Instalar Node.js 18+ (via nvm recomendado)
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
nvm install 18
nvm use 18

# Instalar pnpm
npm install -g pnpm
```

#### 3. Ferramentas Adicionais
```bash
# Git (se não tiver)
sudo apt-get install git  # Ubuntu/Debian
brew install git          # macOS

# Build tools
sudo apt-get install build-essential pkg-config libssl-dev  # Ubuntu/Debian
brew install openssl                                         # macOS
```

---

## 🚀 Setup do Projeto

### 1. Clone do Repositório

```bash
git clone https://github.com/seu-usuario/martinview.git
cd martinview
```

### 2. Setup do Stremio Core

```bash
# Opção A: Como submodule
git submodule add https://github.com/Stremio/stremio-core.git stremio-core
git submodule update --init --recursive

# Opção B: Clone direto (para development)
git clone https://github.com/Stremio/stremio-core.git stremio-core
```

### 3. Configurar Workspace Rust

Criar `Cargo.toml` na raiz:

```toml
[workspace]
members = [
    "stremio-core",
    "backend",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
authors = ["Mike <your-email@example.com>"]
license = "MIT"

[workspace.dependencies]
# Compartilhar dependências entre membros
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### 4. Instalar Dependências do Frontend

```bash
cd web
pnpm install
cd ..
```

---

## 🛠️ Desenvolvimento

### Modo Development (Hot Reload)

#### Terminal 1: Backend Rust
```bash
cd backend
cargo watch -x run
```

#### Terminal 2: Frontend React
```bash
cd web
pnpm dev
```

O frontend estará disponível em `http://localhost:5173`  
O backend API em `http://localhost:8080`

### Build de Produção

```bash
# Backend
cargo build --release

# Frontend
cd web
pnpm build

# Copiar build para servir pelo backend
cp -r web/dist backend/public
```

---

## 🔧 Configuração de IDE

### Visual Studio Code

#### Extensões Recomendadas

Criar `.vscode/extensions.json`:

```json
{
  "recommendations": [
    "rust-lang.rust-analyzer",
    "tamasfe.even-better-toml",
    "serayuzgur.crates",
    "dbaeumer.vscode-eslint",
    "esbenp.prettier-vscode",
    "bradlc.vscode-tailwindcss"
  ]
}
```

#### Settings

Criar `.vscode/settings.json`:

```json
{
  "rust-analyzer.checkOnSave.command": "clippy",
  "editor.formatOnSave": true,
  "[rust]": {
    "editor.defaultFormatter": "rust-lang.rust-analyzer"
  },
  "[typescript]": {
    "editor.defaultFormatter": "esbenp.prettier-vscode"
  },
  "[typescriptreact]": {
    "editor.defaultFormatter": "esbenp.prettier-vscode"
  }
}
```

### IntelliJ IDEA / CLion

1. Instalar plugin "Rust"
2. Importar projeto como "Cargo project"
3. Configurar Rust toolchain em Settings

---

## 🧪 Testes

### Backend (Rust)

```bash
# Rodar todos os testes
cargo test

# Rodar com output detalhado
cargo test -- --nocapture

# Rodar testes de um módulo específico
cargo test storage::

# Rodar com coverage (requer cargo-tarpaulin)
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

### Frontend (React)

```bash
cd web

# Rodar testes unitários
pnpm test

# Rodar com coverage
pnpm test:coverage

# Rodar E2E tests (Playwright)
pnpm test:e2e
```

---

## 📦 Estrutura de Diretórios

```
martinview/
├── Cargo.toml              # Workspace root
├── Cargo.lock
├── stremio-core/           # Submodule
├── backend/                # Backend Rust
│   ├── Cargo.toml
│   ├── src/
│   └── tests/
├── web/                    # Frontend React
│   ├── package.json
│   ├── vite.config.ts
│   ├── src/
│   └── tests/
├── docs/                   # Documentação
├── scripts/                # Scripts úteis
│   ├── dev.sh
│   ├── build-all.sh
│   └── setup.sh
├── .github/
│   └── workflows/
└── docker-compose.yml
```

---

## 🐛 Debugging

### Backend Rust

#### VS Code Launch Configuration

`.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug Backend",
      "cargo": {
        "args": [
          "build",
          "--bin=martinview-backend",
          "--package=martinview-backend"
        ],
        "filter": {
          "name": "martinview-backend",
          "kind": "bin"
        }
      },
      "args": [],
      "cwd": "${workspaceFolder}"
    }
  ]
}
```

#### Logs

```bash
# Habilitar logs detalhados
RUST_LOG=debug cargo run

# Logs específicos de módulo
RUST_LOG=martinview::storage=trace cargo run
```

### Frontend React

```bash
# DevTools do browser
# React DevTools extension
# Redux DevTools (se usar Redux)
```

---

## 🌐 Variáveis de Ambiente

### Backend

Criar `.env` na raiz do projeto:

```bash
# Server
HOST=127.0.0.1
PORT=8080

# Database
DATABASE_URL=sqlite://data/martinview.db

# Media
MEDIA_PATHS=/path/to/media1,/path/to/media2

# TMDb API
TMDB_API_KEY=your_api_key_here

# Logging
RUST_LOG=info,martinview=debug
```

### Frontend

Criar `web/.env`:

```bash
VITE_API_URL=http://localhost:8080
VITE_WS_URL=ws://localhost:8080/ws
```

---

## 📝 Git Workflow

### Branches

- `main` - produção estável
- `development` - desenvolvimento ativo
- `feature/*` - features
- `fix/*` - bug fixes

### Commits

Seguir [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: adiciona player de vídeo
fix: corrige bug no scanner de mídia
docs: atualiza documentação de API
chore: atualiza dependências
```

### Pre-commit Hooks

Instalar [pre-commit](https://pre-commit.com/):

```bash
pip install pre-commit
pre-commit install
```

Criar `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: local
    hooks:
      - id: cargo-fmt
        name: cargo fmt
        entry: cargo fmt
        language: system
        types: [rust]
        pass_filenames: false
        
      - id: cargo-clippy
        name: cargo clippy
        entry: cargo clippy -- -D warnings
        language: system
        types: [rust]
        pass_filenames: false
        
      - id: prettier
        name: prettier
        entry: pnpm prettier --write
        language: system
        types: [javascript, typescript, json]
```

---

## 🚀 Scripts Úteis

### `scripts/dev.sh`

```bash
#!/bin/bash
# Inicia backend e frontend em paralelo

trap 'kill 0' EXIT

cd backend && cargo watch -x run &
cd web && pnpm dev &

wait
```

### `scripts/build-all.sh`

```bash
#!/bin/bash
set -e

echo "Building backend..."
cargo build --release

echo "Building frontend..."
cd web
pnpm build

echo "Copying frontend to backend public/"
mkdir -p ../backend/public
cp -r dist/* ../backend/public/

echo "Build complete!"
```

---

## ❓ Troubleshooting

### Erro: "cannot find -lssl"

```bash
# Ubuntu/Debian
sudo apt-get install libssl-dev pkg-config

# macOS
brew install openssl
export OPENSSL_DIR=$(brew --prefix openssl)
```

### Erro: "wasm32-unknown-unknown not installed"

```bash
rustup target add wasm32-unknown-unknown
```

### Frontend não conecta ao backend

Verificar:
1. Backend está rodando em `http://localhost:8080`
2. CORS configurado corretamente
3. `.env` do frontend tem `VITE_API_URL` correto

---

## 📚 Próximos Passos

1. Leia o [Guia Rust](rust-guide.md) se não conhece Rust
2. Leia o [Guia Frontend](frontend-guide.md) para padrões React
3. Veja [Coding Standards](coding-standards.md) antes de contribuir
4. Explore a [Arquitetura](../architecture/overview.md) do projeto
