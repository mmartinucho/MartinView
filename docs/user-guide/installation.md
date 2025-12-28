# Guia de Instalação - MartinView

## 🎯 Visão Geral

MartinView pode ser instalado de três formas:
1. **Docker** (recomendado) - Mais fácil e rápido
2. **Binary pré-compilado** - Para produção
3. **Build from source** - Para desenvolvimento

---

## 📦 Opção 1: Docker (Recomendado)

### Pré-requisitos
- Docker 20.10+
- Docker Compose 2.0+

### Instalação

```bash
# 1. Baixe o docker-compose.yml
curl -o docker-compose.yml https://raw.githubusercontent.com/seu-usuario/martinview/main/docker-compose.yml

# 2. Configure suas pastas de mídia
nano docker-compose.yml  # Edite os volumes

# 3. Inicie
docker-compose up -d

# 4. Acesse
# http://localhost:8080
```

### Configuração do docker-compose.yml

```yaml
version: '3.8'

services:
  martinview:
    image: martinview/martinview:latest
    container_name: martinview
    ports:
      - "8080:8080"
    volumes:
      # Dados da aplicação
      - ./martinview-data:/app/data
      
      # Suas pastas de mídia (read-only)
      - /path/to/movies:/media/movies:ro
      - /path/to/series:/media/series:ro
      - /path/to/documentaries:/media/docs:ro
    environment:
      # Obrigatório: sua API key do TMDb
      - TMDB_API_KEY=your_api_key_here
      
      # Opcional: configurações
      - RUST_LOG=info
      - HOST=0.0.0.0
      - PORT=8080
    restart: unless-stopped
```

### Comandos Úteis

```bash
# Ver logs
docker-compose logs -f

# Parar
docker-compose down

# Atualizar
docker-compose pull
docker-compose up -d

# Rescan de mídia
docker-compose exec martinview martinview-cli rescan
```

---

## 💾 Opção 2: Binary Pré-compilado

### Download

```bash
# Linux x86_64
curl -LO https://github.com/seu-usuario/martinview/releases/latest/download/martinview-linux-x86_64.tar.gz
tar -xzf martinview-linux-x86_64.tar.gz
sudo mv martinview /usr/local/bin/

# macOS (Intel)
curl -LO https://github.com/seu-usuario/martinview/releases/latest/download/martinview-macos-x86_64.tar.gz
tar -xzf martinview-macos-x86_64.tar.gz
sudo mv martinview /usr/local/bin/

# macOS (Apple Silicon)
curl -LO https://github.com/seu-usuario/martinview/releases/latest/download/martinview-macos-aarch64.tar.gz
tar -xzf martinview-macos-aarch64.tar.gz
sudo mv martinview /usr/local/bin/
```

### Configuração

Criar arquivo de configuração `~/.config/martinview/config.toml`:

```toml
[server]
host = "127.0.0.1"
port = 8080

[database]
path = "~/.local/share/martinview/martinview.db"

[media]
# Paths para suas pastas de mídia
paths = [
    "/home/mike/Videos/Movies",
    "/home/mike/Videos/Series",
    "/mnt/media/Documentaries"
]

# Padrões para ignorar
ignore_patterns = [
    "*.nfo",
    "*.jpg",
    "*.srt",
    "sample.mkv"
]

[tmdb]
api_key = "YOUR_TMDB_API_KEY"

[scanning]
# Auto-scan ao iniciar
auto_scan_on_start = true

# Intervalo de re-scan (em horas, 0 = desabilitado)
rescan_interval = 24

[cache]
# Cache de thumbnails
thumbnails_path = "~/.cache/martinview/thumbnails"

# Tamanho máximo do cache (MB)
max_cache_size = 1000
```

### Executar

```bash
# Primeira execução (vai criar DB e scanear mídia)
martinview --config ~/.config/martinview/config.toml

# Com logs detalhados
RUST_LOG=debug martinview

# Como serviço (systemd)
sudo nano /etc/systemd/system/martinview.service
```

### Serviço Systemd

`/etc/systemd/system/martinview.service`:

```ini
[Unit]
Description=MartinView Media Server
After=network.target

[Service]
Type=simple
User=mike
Group=mike
WorkingDirectory=/home/mike
ExecStart=/usr/local/bin/martinview --config /home/mike/.config/martinview/config.toml
Restart=on-failure
RestartSec=10

# Logs
StandardOutput=journal
StandardError=journal

[Install]
WantedBy=multi-user.target
```

```bash
# Habilitar e iniciar
sudo systemctl daemon-reload
sudo systemctl enable martinview
sudo systemctl start martinview

# Ver status
sudo systemctl status martinview

# Ver logs
sudo journalctl -u martinview -f
```

---

## 🛠️ Opção 3: Build from Source

### Pré-requisitos
- Rust 1.70+
- Node.js 18+
- pnpm 8+
- Git

Ver [Setup Guide](../development/setup.md) para detalhes.

### Build

```bash
# 1. Clone
git clone https://github.com/seu-usuario/martinview.git
cd martinview

# 2. Setup stremio-core
git submodule update --init --recursive

# 3. Build backend
cargo build --release

# 4. Build frontend
cd web
pnpm install
pnpm build
cd ..

# 5. Copiar frontend para backend
mkdir -p backend/public
cp -r web/dist/* backend/public/

# 6. Executar
./target/release/martinview
```

---

## 🔑 Obter API Key do TMDb

MartinView usa o TMDb para buscar metadados de filmes e séries.

1. Criar conta em [themoviedb.org](https://www.themoviedb.org/signup)
2. Ir em Settings → API
3. Solicitar API Key (escolher "Developer")
4. Copiar a "API Key (v3 auth)"
5. Adicionar no config ou variável de ambiente

```bash
# Variável de ambiente
export TMDB_API_KEY="sua_key_aqui"
```

---

## 📂 Organização de Mídia Recomendada

MartinView funciona melhor com uma estrutura organizada:

### Filmes

```
/media/movies/
├── Avatar (2009)/
│   ├── Avatar (2009).mkv
│   └── Avatar (2009).srt
├── Inception (2010)/
│   └── Inception (2010).mp4
└── The Matrix (1999)/
    └── The Matrix (1999).mkv
```

### Séries

```
/media/series/
├── Breaking Bad/
│   ├── Season 01/
│   │   ├── Breaking Bad - S01E01.mkv
│   │   ├── Breaking Bad - S01E02.mkv
│   │   └── ...
│   ├── Season 02/
│   │   └── ...
│   └── ...
└── Game of Thrones/
    └── ...
```

### Padrões de Nome Suportados

**Filmes:**
- `Movie Name (Year).ext`
- `Movie.Name.Year.ext`
- `Movie.Name.Year.1080p.ext`

**Séries:**
- `Show Name - S01E01.ext`
- `Show.Name.S01E01.ext`
- `Show Name - 1x01.ext`

---

## ✅ Verificação da Instalação

### 1. Teste de API

```bash
# Health check
curl http://localhost:8080/api/health

# Resposta esperada:
# {"status":"ok","version":"0.1.0"}
```

### 2. Acesse a Web UI

Abra `http://localhost:8080` no navegador.

### 3. Verifique o Scan

```bash
# Via CLI (binary install)
martinview-cli status

# Via Docker
docker-compose exec martinview martinview-cli status
```

---

## 🔄 Atualização

### Docker

```bash
docker-compose pull
docker-compose up -d
```

### Binary

```bash
# Download nova versão
curl -LO https://github.com/seu-usuario/martinview/releases/latest/download/martinview-linux-x86_64.tar.gz
tar -xzf martinview-linux-x86_64.tar.gz
sudo mv martinview /usr/local/bin/

# Reiniciar serviço
sudo systemctl restart martinview
```

### Source

```bash
git pull
git submodule update --recursive
cargo build --release
cd web && pnpm install && pnpm build
```

---

## 🗑️ Desinstalação

### Docker

```bash
docker-compose down -v  # Remove também os volumes
rm docker-compose.yml
```

### Binary

```bash
# Parar serviço
sudo systemctl stop martinview
sudo systemctl disable martinview
sudo rm /etc/systemd/system/martinview.service

# Remover binário
sudo rm /usr/local/bin/martinview

# Remover dados
rm -rf ~/.local/share/martinview
rm -rf ~/.config/martinview
rm -rf ~/.cache/martinview
```

---

## ❓ Problemas Comuns

### Porta 8080 já em uso

```bash
# Mudar porta no config.toml
port = 8081

# Ou via Docker
# Editar docker-compose.yml: "8081:8080"
```

### Mídia não aparece

1. Verificar permissões das pastas
2. Verificar padrão de nomes
3. Forçar re-scan:
   ```bash
   martinview-cli rescan --force
   ```

### TMDb não funciona

1. Verificar API key
2. Verificar conexão internet
3. Ver logs: `RUST_LOG=martinview::addons::metadata=debug`

---

## 🆘 Suporte

- GitHub Issues: [github.com/seu-usuario/martinview/issues](https://github.com/seu-usuario/martinview/issues)
- Discord: [Link]
- Email: support@martinview.com

---

**Próximos passos:**
- [Adicionar Mídia](adding-media.md)
- [Instalar Addons](addons.md)
- [Troubleshooting](troubleshooting.md)
